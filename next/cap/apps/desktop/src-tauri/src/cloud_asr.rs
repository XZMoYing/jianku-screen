use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64_STANDARD};
use cap_project::{CaptionSegment, CaptionSettings, CaptionWord};
use reqwest::multipart::{Form, Part};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::path::Path;
use std::time::Duration;
use uuid::Uuid;

use crate::captions::{
    CaptionData, caption_text_from_words, caption_word_chunks, clamp_caption_word_durations,
    extract_audio_from_video,
};
use crate::general_settings::GeneralSettingsStore;

pub const DEFAULT_DOUBAO_ENDPOINT: &str =
    "https://openspeech.bytedance.com/api/v3/auc/bigmodel/recognize/flash";
pub const DEFAULT_DOUBAO_RESOURCE_ID: &str = "volc.bigasr.auc_turbo";
pub const DEFAULT_QWEN_ENDPOINT: &str =
    "https://dashscope.aliyuncs.com/compatible-mode/v1/chat/completions";
pub const DEFAULT_QWEN_MODEL: &str = "qwen3-asr-flash";
pub const DEFAULT_OPENAI_ENDPOINT: &str = "https://api.openai.com/v1/audio/transcriptions";
pub const DEFAULT_OPENAI_MODEL: &str = "whisper-1";

#[derive(Debug, Serialize, Deserialize, Type, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub enum CloudAsrProvider {
    #[default]
    Doubao,
    Qwen,
    OpenAiCompatible,
}

#[derive(Debug, Serialize, Deserialize, Type, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CloudAsrSettings {
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub provider: CloudAsrProvider,
    #[serde(default = "default_doubao_endpoint")]
    pub doubao_endpoint: String,
    #[serde(default)]
    pub doubao_app_id: String,
    #[serde(default)]
    pub doubao_access_token: String,
    #[serde(default = "default_doubao_resource_id")]
    pub doubao_resource_id: String,
    #[serde(default = "default_qwen_endpoint")]
    pub qwen_endpoint: String,
    #[serde(default)]
    pub qwen_api_key: String,
    #[serde(default = "default_qwen_model")]
    pub qwen_model: String,
    #[serde(default = "default_openai_endpoint")]
    pub openai_endpoint: String,
    #[serde(default)]
    pub openai_api_key: String,
    #[serde(default = "default_openai_model")]
    pub openai_model: String,
}

fn default_doubao_endpoint() -> String {
    DEFAULT_DOUBAO_ENDPOINT.to_string()
}

fn default_doubao_resource_id() -> String {
    DEFAULT_DOUBAO_RESOURCE_ID.to_string()
}

fn default_qwen_endpoint() -> String {
    DEFAULT_QWEN_ENDPOINT.to_string()
}

fn default_qwen_model() -> String {
    DEFAULT_QWEN_MODEL.to_string()
}

fn default_openai_endpoint() -> String {
    DEFAULT_OPENAI_ENDPOINT.to_string()
}

fn default_openai_model() -> String {
    DEFAULT_OPENAI_MODEL.to_string()
}

impl Default for CloudAsrSettings {
    fn default() -> Self {
        Self {
            mode: "local".to_string(),
            provider: CloudAsrProvider::Doubao,
            doubao_endpoint: default_doubao_endpoint(),
            doubao_app_id: String::new(),
            doubao_access_token: String::new(),
            doubao_resource_id: default_doubao_resource_id(),
            qwen_endpoint: default_qwen_endpoint(),
            qwen_api_key: String::new(),
            qwen_model: default_qwen_model(),
            openai_endpoint: default_openai_endpoint(),
            openai_api_key: String::new(),
            openai_model: default_openai_model(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Type, Clone)]
#[serde(rename_all = "camelCase")]
pub struct CloudAsrRequest {
    pub provider: CloudAsrProvider,
    pub endpoint: String,
    pub api_key: String,
    pub app_id: Option<String>,
    pub resource_id: Option<String>,
    pub model: Option<String>,
    pub language: String,
}

#[derive(Debug, Clone)]
struct WavPcm {
    sample_rate: u32,
    samples: Vec<i16>,
}

fn read_mono_wav_16bit(path: &Path) -> Result<WavPcm, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("无法读取提取的音频文件：{e}"))?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("音频格式不是有效的 WAV 文件".to_string());
    }

    let mut offset = 12usize;
    let mut sample_rate = 16000u32;
    let mut channels = 1u16;
    let mut bits_per_sample = 16u16;
    let mut data_slice: Option<&[u8]> = None;

    while offset + 8 <= bytes.len() {
        let chunk_id = &bytes[offset..offset + 4];
        let chunk_size = u32::from_le_bytes([
            bytes[offset + 4],
            bytes[offset + 5],
            bytes[offset + 6],
            bytes[offset + 7],
        ]) as usize;
        let body_start = offset + 8;
        let body_end = body_start.saturating_add(chunk_size).min(bytes.len());

        if chunk_id == b"fmt " && body_end - body_start >= 16 {
            channels = u16::from_le_bytes([bytes[body_start + 2], bytes[body_start + 3]]);
            sample_rate = u32::from_le_bytes([
                bytes[body_start + 4],
                bytes[body_start + 5],
                bytes[body_start + 6],
                bytes[body_start + 7],
            ]);
            bits_per_sample = u16::from_le_bytes([bytes[body_start + 14], bytes[body_start + 15]]);
        } else if chunk_id == b"data" {
            data_slice = Some(&bytes[body_start..body_end]);
            break;
        }

        offset = body_end + (chunk_size % 2);
    }

    let data = data_slice.ok_or_else(|| "WAV 文件缺少音频数据段".to_string())?;
    if bits_per_sample != 16 {
        return Err(format!("不支持的 WAV 位深：{bits_per_sample}"));
    }

    let ch = channels.max(1) as usize;
    let frame_bytes = ch * 2;
    let frame_count = data.len() / frame_bytes;
    let mut samples = Vec::with_capacity(frame_count);
    for i in 0..frame_count {
        let mut sum = 0i32;
        for c in 0..ch {
            let idx = i * frame_bytes + c * 2;
            sum += i16::from_le_bytes([data[idx], data[idx + 1]]) as i32;
        }
        samples.push((sum / ch as i32) as i16);
    }

    Ok(WavPcm {
        sample_rate: sample_rate.max(8000),
        samples,
    })
}

fn encode_mono_wav_16bit(sample_rate: u32, samples: &[i16]) -> Vec<u8> {
    let data_bytes = (samples.len() * 2) as u32;
    let riff_size = 36u32.saturating_add(data_bytes);
    let byte_rate = sample_rate * 2;

    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes()); // block align
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());
    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

/// Split PCM audio into speech intervals `(start_sample, end_sample)` for chunked
/// transcription or timestamp alignment when an API only returns plain text.
fn detect_speech_chunks(
    samples: &[i16],
    sample_rate: u32,
    max_chunk_secs: f32,
    min_silence_secs: f32,
) -> Vec<(usize, usize)> {
    if samples.is_empty() {
        return Vec::new();
    }
    let sr = sample_rate as usize;
    let frame_len = (sr / 50).max(1); // 20ms frames
    let frame_count = samples.len().div_ceil(frame_len);
    let mut rms_values = Vec::with_capacity(frame_count);
    let mut peak_rms = 0.0f32;

    for f in 0..frame_count {
        let start = f * frame_len;
        let end = (start + frame_len).min(samples.len());
        let mut sum_sq = 0.0f64;
        for &s in &samples[start..end] {
            let v = s as f64 / 32768.0;
            sum_sq += v * v;
        }
        let rms = (sum_sq / (end - start).max(1) as f64).sqrt() as f32;
        if rms > peak_rms {
            peak_rms = rms;
        }
        rms_values.push(rms);
    }

    let threshold = (peak_rms * 0.08).clamp(0.006, 0.035);
    let min_silence_frames = ((min_silence_secs * 50.0).round() as usize).max(4);
    let pad_frames = 6usize; // 120ms padding
    let max_chunk_frames = ((max_chunk_secs * 50.0).round() as usize).max(100);

    let mut raw_ranges: Vec<(usize, usize)> = Vec::new();
    let mut in_speech = false;
    let mut speech_start = 0usize;
    let mut silence_run = 0usize;

    for (idx, &rms) in rms_values.iter().enumerate() {
        let voiced = rms >= threshold;
        if voiced {
            if !in_speech {
                in_speech = true;
                speech_start = idx.saturating_sub(pad_frames);
            }
            silence_run = 0;
        } else if in_speech {
            silence_run += 1;
            if silence_run >= min_silence_frames {
                let speech_end = (idx.saturating_sub(silence_run) + pad_frames).min(frame_count);
                if speech_end > speech_start {
                    raw_ranges.push((speech_start, speech_end));
                }
                in_speech = false;
                silence_run = 0;
            }
        }
    }
    if in_speech {
        raw_ranges.push((speech_start, frame_count));
    }

    if raw_ranges.is_empty() {
        raw_ranges.push((0, frame_count));
    }

    // Merge tiny nearby gaps and split overly long intervals at lowest-energy frame
    let mut merged: Vec<(usize, usize)> = Vec::new();
    for (s, e) in raw_ranges {
        if let Some(last) = merged.last_mut()
            && s <= last.1 + 12
            && (e - last.0) <= max_chunk_frames
        {
            last.1 = e;
            continue;
        }
        merged.push((s, e));
    }

    let mut final_chunks = Vec::new();
    for (mut start, end) in merged {
        while end > start + max_chunk_frames {
            let search_lo = start + (max_chunk_frames * 65 / 100);
            let search_hi = (start + max_chunk_frames).min(end);
            let mut split_at = search_hi;
            let mut lowest = f32::MAX;
            for (idx, &rms) in rms_values[search_lo..search_hi].iter().enumerate() {
                if rms < lowest {
                    lowest = rms;
                    split_at = search_lo + idx;
                }
            }
            if split_at <= start {
                split_at = search_hi;
            }
            final_chunks.push((
                (start * frame_len).min(samples.len()),
                (split_at * frame_len).min(samples.len()),
            ));
            start = split_at;
        }
        if end > start {
            final_chunks.push((
                (start * frame_len).min(samples.len()),
                (end * frame_len).min(samples.len()),
            ));
        }
    }

    final_chunks
}

fn tokenize_text_for_words(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut latin_buf = String::new();

    let flush_latin = |buf: &mut String, out: &mut Vec<String>| {
        if !buf.is_empty() {
            out.push(std::mem::take(buf));
        }
    };

    for ch in text.chars() {
        if ch.is_whitespace() {
            flush_latin(&mut latin_buf, &mut tokens);
            continue;
        }
        let is_cjk = matches!(
            ch as u32,
            0x4E00..=0x9FFF | 0x3400..=0x4DBF | 0x3040..=0x30FF | 0xAC00..=0xD7AF
        );
        let is_punct = matches!(
            ch,
            '，' | '。'
                | '！'
                | '？'
                | '、'
                | '；'
                | '：'
                | ','
                | '.'
                | '!'
                | '?'
                | ';'
                | ':'
        );
        if is_cjk {
            flush_latin(&mut latin_buf, &mut tokens);
            tokens.push(ch.to_string());
        } else if is_punct {
            if !latin_buf.is_empty() {
                latin_buf.push(ch);
                flush_latin(&mut latin_buf, &mut tokens);
            } else if let Some(last) = tokens.last_mut() {
                last.push(ch);
            }
        } else {
            latin_buf.push(ch);
        }
    }
    flush_latin(&mut latin_buf, &mut tokens);
    tokens
}

fn words_from_timed_text(text: &str, start: f32, end: f32) -> Vec<CaptionWord> {
    let tokens = tokenize_text_for_words(text.trim());
    if tokens.is_empty() {
        return Vec::new();
    }
    let duration = (end - start).max(0.15);
    let weights: Vec<f32> = tokens
        .iter()
        .map(|t| (t.chars().count() as f32).max(1.0))
        .collect();
    let total_weight: f32 = weights.iter().sum::<f32>().max(1.0);
    let mut cursor = start;
    let mut out = Vec::with_capacity(tokens.len());
    for (token, w) in tokens.into_iter().zip(weights) {
        let span = duration * (w / total_weight);
        let next = (cursor + span).min(start + duration);
        out.push(CaptionWord {
            text: token,
            start: cursor,
            end: next.max(cursor + 0.04),
        });
        cursor = next;
    }
    out
}

fn build_caption_data_from_words(words: Vec<CaptionWord>) -> Result<CaptionData, String> {
    let mut words = clamp_caption_word_durations(words);
    words.retain(|w| !w.text.trim().is_empty());
    if words.is_empty() {
        return Err("云端识别未检测到有效语音内容".to_string());
    }

    let mut segments = Vec::new();
    for (idx, chunk) in caption_word_chunks(&words).into_iter().enumerate() {
        let text = caption_text_from_words(chunk);
        let start = chunk.first().map(|w| w.start).unwrap_or(0.0);
        let end = chunk.last().map(|w| w.end).unwrap_or(start + 0.1);
        segments.push(CaptionSegment {
            id: format!("segment-{idx}"),
            start,
            end,
            text,
            words: chunk.to_vec(),
        });
    }

    Ok(CaptionData {
        segments,
        settings: Some(CaptionSettings::default()),
    })
}

fn build_http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(180))
        .build()
        .map_err(|e| format!("初始化云端 HTTP 客户端失败：{e}"))
}

// ── 1. 火山引擎 · 豆包大模型录音文件识别极速版 (Flash API) ────────────────────

#[derive(Deserialize)]
struct DoubaoResponse {
    result: Option<DoubaoResult>,
    message: Option<String>,
    error: Option<String>,
}

#[derive(Deserialize)]
struct DoubaoResult {
    text: Option<String>,
    utterances: Option<Vec<DoubaoUtterance>>,
}

#[derive(Deserialize)]
struct DoubaoUtterance {
    text: Option<String>,
    start_time: Option<f64>,
    end_time: Option<f64>,
    words: Option<Vec<DoubaoWord>>,
}

#[derive(Deserialize)]
struct DoubaoWord {
    text: Option<String>,
    start_time: Option<f64>,
    end_time: Option<f64>,
}

fn parse_doubao_response(
    raw: &str,
    offset_secs: f32,
    chunk_duration_secs: f32,
) -> Result<Vec<CaptionWord>, String> {
    let parsed: DoubaoResponse = serde_json::from_str(raw)
        .map_err(|e| format!("豆包接口返回解析失败：{e}（响应：{}）", &raw[..raw.len().min(200)]))?;

    if let Some(err) = parsed.error.filter(|s| !s.trim().is_empty()) {
        return Err(format!("豆包识别失败：{err}"));
    }

    let Some(result) = parsed.result else {
        if let Some(msg) = parsed.message.filter(|s| !s.trim().is_empty()) {
            return Err(format!("豆包识别失败：{msg}"));
        }
        return Ok(Vec::new());
    };

    let mut words = Vec::new();
    if let Some(utterances) = result.utterances {
        for utt in utterances {
            let utt_start = offset_secs + (utt.start_time.unwrap_or(0.0) / 1000.0) as f32;
            let utt_end = offset_secs
                + (utt
                    .end_time
                    .unwrap_or((chunk_duration_secs * 1000.0) as f64)
                    / 1000.0) as f32;

            let mut pushed_words = false;
            if let Some(utt_words) = utt.words {
                for w in utt_words {
                    let text = w.text.unwrap_or_default().trim().to_string();
                    if text.is_empty() {
                        continue;
                    }
                    let start = offset_secs + (w.start_time.unwrap_or(0.0) / 1000.0) as f32;
                    let end = offset_secs
                        + (w.end_time.unwrap_or((start - offset_secs) as f64 * 1000.0 + 180.0)
                            / 1000.0) as f32;
                    words.push(CaptionWord {
                        text,
                        start,
                        end: end.max(start + 0.05),
                    });
                    pushed_words = true;
                }
            }
            if !pushed_words
                && let Some(text) = utt.text
                && !text.trim().is_empty()
            {
                words.extend(words_from_timed_text(&text, utt_start, utt_end));
            }
        }
    }

    if words.is_empty()
        && let Some(text) = result.text
        && !text.trim().is_empty()
    {
        words.extend(words_from_timed_text(
            &text,
            offset_secs,
            offset_secs + chunk_duration_secs,
        ));
    }

    Ok(words)
}

async fn transcribe_doubao(
    client: &reqwest::Client,
    wav: &WavPcm,
    req: &CloudAsrRequest,
) -> Result<CaptionData, String> {
    let app_id = req.app_id.as_deref().unwrap_or("").trim();
    let access_token = req.api_key.trim();
    if app_id.is_empty() || access_token.is_empty() {
        return Err("请先填写豆包语音的 App ID 和 Access Token".to_string());
    }
    let endpoint = if req.endpoint.trim().is_empty() {
        DEFAULT_DOUBAO_ENDPOINT
    } else {
        req.endpoint.trim()
    };
    let resource_id = req
        .resource_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_DOUBAO_RESOURCE_ID);

    // Chunk at up to 90s intervals so Base64 WAV stays compact & fast
    let chunks = detect_speech_chunks(&wav.samples, wav.sample_rate, 90.0, 0.8);
    let mut all_words = Vec::new();

    for (start_sample, end_sample) in chunks {
        let slice = &wav.samples[start_sample..end_sample];
        if slice.is_empty() {
            continue;
        }
        let offset_secs = start_sample as f32 / wav.sample_rate as f32;
        let duration_secs = slice.len() as f32 / wav.sample_rate as f32;
        let wav_bytes = encode_mono_wav_16bit(wav.sample_rate, slice);
        let b64 = BASE64_STANDARD.encode(&wav_bytes);

        let mut audio_obj = serde_json::json!({
            "data": b64,
            "format": "wav",
            "rate": wav.sample_rate,
            "bits": 16,
            "channel": 1,
        });
        if req.language != "auto" && !req.language.trim().is_empty() {
            audio_obj["language"] = serde_json::Value::String(req.language.clone());
        }

        let body = serde_json::json!({
            "user": { "uid": "jianku-screen-next" },
            "audio": audio_obj,
            "request": {
                "model_name": "bigmodel",
                "enable_itn": true,
                "enable_punc": true,
                "show_utterances": true,
            }
        });

        let response = client
            .post(endpoint)
            .header("Content-Type", "application/json")
            .header("X-Api-App-Key", app_id)
            .header("X-Api-Access-Key", access_token)
            .header("X-Api-Resource-Id", resource_id)
            .header("X-Api-Request-Id", Uuid::new_v4().to_string())
            .header("X-Api-Sequence", "-1")
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("请求豆包语音接口失败：{e}"))?;

        let status = response.status();
        let api_status = response
            .headers()
            .get("x-api-status-code")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let api_msg = response
            .headers()
            .get("x-api-message")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let text = response
            .text()
            .await
            .map_err(|e| format!("读取豆包接口响应失败：{e}"))?;

        if !status.is_success() || (!api_status.is_empty() && api_status != "20000000") {
            let detail = if !api_msg.is_empty() {
                format!("{api_status} {api_msg}")
            } else {
                text.chars().take(240).collect()
            };
            return Err(format!("豆包识别接口返回异常（HTTP {status}）：{detail}"));
        }

        all_words.extend(parse_doubao_response(&text, offset_secs, duration_secs)?);
    }

    build_caption_data_from_words(all_words)
}

// ── 2. 阿里云百炼 · 通义千问语音大模型 (qwen3-asr-flash) ─────────────────────

#[derive(Deserialize)]
struct QwenChatResponse {
    choices: Option<Vec<QwenChoice>>,
    error: Option<QwenError>,
}

#[derive(Deserialize)]
struct QwenChoice {
    message: Option<QwenMessage>,
}

#[derive(Deserialize)]
struct QwenMessage {
    content: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct QwenError {
    message: Option<String>,
}

fn extract_qwen_text(raw: &str) -> Result<String, String> {
    let parsed: QwenChatResponse = serde_json::from_str(raw)
        .map_err(|e| format!("千问接口返回解析失败：{e}"))?;
    if let Some(err) = parsed.error.and_then(|e| e.message) {
        return Err(format!("千问识别失败：{err}"));
    }
    let Some(content) = parsed
        .choices
        .and_then(|mut c| c.pop())
        .and_then(|c| c.message)
        .and_then(|m| m.content)
    else {
        return Ok(String::new());
    };
    if let Some(s) = content.as_str() {
        return Ok(s.trim().to_string());
    }
    if let Some(arr) = content.as_array() {
        let joined = arr
            .iter()
            .filter_map(|v| v.get("text").and_then(|t| t.as_str()))
            .collect::<Vec<_>>()
            .join("");
        return Ok(joined.trim().to_string());
    }
    Ok(String::new())
}

async fn transcribe_qwen(
    client: &reqwest::Client,
    wav: &WavPcm,
    req: &CloudAsrRequest,
    hints: &[String],
) -> Result<CaptionData, String> {
    let api_key = req.api_key.trim();
    if api_key.is_empty() {
        return Err("请先填写阿里云百炼（千问）API Key".to_string());
    }
    let endpoint = if req.endpoint.trim().is_empty() {
        DEFAULT_QWEN_ENDPOINT
    } else {
        req.endpoint.trim()
    };
    let model = req
        .model
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_QWEN_MODEL);

    // Split on natural speech pauses (max ~15s chunks) so each returned utterance
    // aligns tightly to real audio intervals on the timeline.
    let chunks = detect_speech_chunks(&wav.samples, wav.sample_rate, 15.0, 0.45);
    let mut all_words = Vec::new();
    let system_prompt = if hints.is_empty() {
        None
    } else {
        Some(hints.join("、"))
    };

    for (start_sample, end_sample) in chunks {
        let slice = &wav.samples[start_sample..end_sample];
        if slice.len() < (wav.sample_rate as usize / 6) {
            continue;
        }
        let start_secs = start_sample as f32 / wav.sample_rate as f32;
        let end_secs = end_sample as f32 / wav.sample_rate as f32;
        let wav_bytes = encode_mono_wav_16bit(wav.sample_rate, slice);
        let data_url = format!("data:audio/wav;base64,{}", BASE64_STANDARD.encode(&wav_bytes));

        let mut messages = Vec::new();
        if let Some(prompt) = &system_prompt {
            messages.push(serde_json::json!({
                "role": "system",
                "content": [{ "text": prompt }]
            }));
        }
        messages.push(serde_json::json!({
            "role": "user",
            "content": [{
                "type": "input_audio",
                "input_audio": { "data": data_url }
            }]
        }));

        let mut body = serde_json::json!({
            "model": model,
            "messages": messages,
            "stream": false,
        });
        if req.language != "auto" && !req.language.trim().is_empty() {
            body["extra_body"] = serde_json::json!({
                "asr_options": {
                    "language": req.language,
                    "enable_itn": true
                }
            });
        }

        let response = client
            .post(endpoint)
            .bearer_auth(api_key)
            .header("Content-Type", "application/json")
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("请求千问语音接口失败：{e}"))?;

        let status = response.status();
        let raw = response
            .text()
            .await
            .map_err(|e| format!("读取千问接口响应失败：{e}"))?;
        if !status.is_success() {
            let preview: String = raw.chars().take(240).collect();
            return Err(format!("千问识别接口返回异常（HTTP {status}）：{preview}"));
        }

        let text = extract_qwen_text(&raw)?;
        if !text.is_empty() {
            all_words.extend(words_from_timed_text(&text, start_secs, end_secs));
        }
    }

    build_caption_data_from_words(all_words)
}

// ── 3. OpenAI 兼容语音转写接口 (OpenAI / Groq / 硅基流动 / 自建网关) ─────────

#[derive(Deserialize)]
struct OpenAiVerboseResponse {
    text: Option<String>,
    words: Option<Vec<OpenAiWord>>,
    segments: Option<Vec<OpenAiSegment>>,
    error: Option<OpenAiError>,
}

#[derive(Deserialize)]
struct OpenAiWord {
    word: String,
    start: f32,
    end: f32,
}

#[derive(Deserialize)]
struct OpenAiSegment {
    text: String,
    start: f32,
    end: f32,
}

#[derive(Deserialize)]
struct OpenAiError {
    message: Option<String>,
}

fn parse_openai_response(
    raw: &str,
    offset_secs: f32,
    chunk_duration_secs: f32,
) -> Result<Vec<CaptionWord>, String> {
    let parsed: OpenAiVerboseResponse = serde_json::from_str(raw)
        .map_err(|e| format!("OpenAI 兼容接口返回解析失败：{e}"))?;
    if let Some(msg) = parsed.error.and_then(|e| e.message) {
        return Err(format!("云端转写失败：{msg}"));
    }

    if let Some(words) = parsed.words
        && !words.is_empty()
    {
        return Ok(words
            .into_iter()
            .filter_map(|w| {
                let text = w.word.trim().to_string();
                if text.is_empty() {
                    return None;
                }
                let start = offset_secs + w.start;
                let end = (offset_secs + w.end).max(start + 0.05);
                Some(CaptionWord { text, start, end })
            })
            .collect());
    }

    if let Some(segments) = parsed.segments
        && !segments.is_empty()
    {
        let mut out = Vec::new();
        for seg in segments {
            if !seg.text.trim().is_empty() {
                out.extend(words_from_timed_text(
                    &seg.text,
                    offset_secs + seg.start,
                    offset_secs + seg.end,
                ));
            }
        }
        return Ok(out);
    }

    if let Some(text) = parsed.text
        && !text.trim().is_empty()
    {
        return Ok(words_from_timed_text(
            &text,
            offset_secs,
            offset_secs + chunk_duration_secs,
        ));
    }

    Ok(Vec::new())
}

async fn transcribe_openai_compatible(
    client: &reqwest::Client,
    wav: &WavPcm,
    req: &CloudAsrRequest,
    hints: &[String],
) -> Result<CaptionData, String> {
    let api_key = req.api_key.trim();
    if api_key.is_empty() {
        return Err("请先填写云端语音 API Key".to_string());
    }
    let endpoint = if req.endpoint.trim().is_empty() {
        DEFAULT_OPENAI_ENDPOINT
    } else {
        req.endpoint.trim()
    };
    let model = req
        .model
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_OPENAI_MODEL);

    // Keep chunks under ~180s (~5.7MB WAV) so every OpenAI-compatible gateway accepts them
    let chunks = detect_speech_chunks(&wav.samples, wav.sample_rate, 180.0, 0.8);
    let mut all_words = Vec::new();
    let prompt = if hints.is_empty() {
        None
    } else {
        Some(hints.join(", "))
    };

    for (start_sample, end_sample) in chunks {
        let slice = &wav.samples[start_sample..end_sample];
        if slice.is_empty() {
            continue;
        }
        let offset_secs = start_sample as f32 / wav.sample_rate as f32;
        let duration_secs = slice.len() as f32 / wav.sample_rate as f32;
        let wav_bytes = encode_mono_wav_16bit(wav.sample_rate, slice);

        let file_part = Part::bytes(wav_bytes)
            .file_name("audio.wav")
            .mime_str("audio/wav")
            .map_err(|e| format!("构造音频表单失败：{e}"))?;

        let mut form = Form::new()
            .part("file", file_part)
            .text("model", model.to_string())
            .text("response_format", "verbose_json")
            .text("timestamp_granularities[]", "word")
            .text("timestamp_granularities[]", "segment");

        if req.language != "auto" && !req.language.trim().is_empty() {
            form = form.text("language", req.language.clone());
        }
        if let Some(p) = &prompt {
            form = form.text("prompt", p.clone());
        }

        let response = client
            .post(endpoint)
            .bearer_auth(api_key)
            .multipart(form)
            .send()
            .await
            .map_err(|e| format!("请求云端转写接口失败：{e}"))?;

        let status = response.status();
        let raw = response
            .text()
            .await
            .map_err(|e| format!("读取云端转写响应失败：{e}"))?;
        if !status.is_success() {
            let preview: String = raw.chars().take(240).collect();
            return Err(format!("云端转写接口返回异常（HTTP {status}）：{preview}"));
        }

        all_words.extend(parse_openai_response(&raw, offset_secs, duration_secs)?);
    }

    build_caption_data_from_words(all_words)
}

#[tauri::command]
#[specta::specta]
#[tracing::instrument(skip_all)]
pub async fn transcribe_audio_cloud(
    app: tauri::AppHandle,
    video_path: String,
    request: CloudAsrRequest,
) -> Result<CaptionData, String> {
    if !Path::new(&video_path).exists() {
        return Err("未找到录制音频源目录".to_string());
    }

    let temp_dir =
        tempfile::tempdir().map_err(|e| format!("创建临时音频目录失败：{e}"))?;
    let audio_path = temp_dir.path().join("audio.wav");
    extract_audio_from_video(&video_path, &audio_path).await?;

    let wav = read_mono_wav_16bit(&audio_path)?;
    let client = build_http_client()?;
    let hints = GeneralSettingsStore::get(&app)
        .ok()
        .flatten()
        .map(|s| s.transcription_hints)
        .unwrap_or_default();

    match request.provider {
        CloudAsrProvider::Doubao => transcribe_doubao(&client, &wav, &request).await,
        CloudAsrProvider::Qwen => transcribe_qwen(&client, &wav, &request, &hints).await,
        CloudAsrProvider::OpenAiCompatible => {
            transcribe_openai_compatible(&client, &wav, &request, &hints).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_doubao_utterances_with_word_timestamps() {
        let json = r#"{
            "result": {
                "text": "你好世界",
                "utterances": [{
                    "text": "你好世界",
                    "start_time": 500,
                    "end_time": 1700,
                    "words": [
                        { "text": "你好", "start_time": 500, "end_time": 1000 },
                        { "text": "世界", "start_time": 1050, "end_time": 1700 }
                    ]
                }]
            }
        }"#;
        let words = parse_doubao_response(json, 10.0, 2.0).unwrap();
        assert_eq!(words.len(), 2);
        assert_eq!(words[0].text, "你好");
        assert!((words[0].start - 10.5).abs() < 0.01);
        assert!((words[1].end - 11.7).abs() < 0.01);
    }

    #[test]
    fn parses_openai_verbose_json_words() {
        let json = r#"{
            "text": "Hello world",
            "words": [
                { "word": "Hello", "start": 0.2, "end": 0.6 },
                { "word": "world", "start": 0.7, "end": 1.1 }
            ]
        }"#;
        let words = parse_openai_response(json, 5.0, 2.0).unwrap();
        assert_eq!(words.len(), 2);
        assert_eq!(words[0].text, "Hello");
        assert!((words[0].start - 5.2).abs() < 0.01);
        assert!((words[1].end - 6.1).abs() < 0.01);
    }

    #[test]
    fn detects_speech_chunks_and_aligns_qwen_text() {
        let sr = 16000u32;
        let mut samples = vec![0i16; sr as usize * 3];
        // Add voiced speech energy from 0.5s..1.2s and 2.0s..2.6s
        for s in &mut samples[8000..19200] {
            *s = 6000;
        }
        for s in &mut samples[32000..41600] {
            *s = 6000;
        }
        let chunks = detect_speech_chunks(&samples, sr, 15.0, 0.4);
        assert_eq!(chunks.len(), 2);

        let aligned = words_from_timed_text("你好，千问语音", 0.5, 1.2);
        assert_eq!(aligned.len(), 6);
        assert!((aligned[0].start - 0.5).abs() < 0.01);
        assert!((aligned.last().unwrap().end - 1.2).abs() < 0.05);
    }

    #[test]
    fn wav_roundtrip_preserves_samples() {
        let original = vec![0i16, 1200, -1200, 30000, -30000];
        let bytes = encode_mono_wav_16bit(16000, &original);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.wav");
        std::fs::write(&path, &bytes).unwrap();
        let decoded = read_mono_wav_16bit(&path).unwrap();
        assert_eq!(decoded.sample_rate, 16000);
        assert_eq!(decoded.samples, original);
    }
}
