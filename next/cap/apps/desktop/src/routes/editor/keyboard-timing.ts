import type {
	KeyboardTrackSegment,
	KeyPressDisplay,
	MainTrackGaps,
} from "~/utils/tauri";
import { clipGapBefore } from "./clip-transitions";

type TimelineSignatureInput = {
	segments: Array<{
		start: number;
		end: number;
		timescale: number;
		recordingSegment?: number | null;
		id?: string | null;
	}>;
	mainTrackGaps?: MainTrackGaps;
	transitions?: Array<{
		segmentIndex: number;
		type: string;
		duration: number;
	}> | null;
	textSegments?: Array<{
		start: number;
		end: number;
		enabled?: boolean;
		layout?: string;
	}> | null;
};

function rebaseKeys(
	segment: KeyboardTrackSegment,
	oldStart: number,
	mapTime: (time: number) => number,
) {
	const newStart = mapTime(oldStart);
	for (const key of segment.keys ?? []) {
		key.timeOffset = Math.max(
			0,
			(mapTime(oldStart + key.timeOffset / 1000) - newStart) * 1000,
		);
	}
	segment.start = newStart;
	segment.end = Math.max(newStart, mapTime(segment.end));
}

export function mapKeyboardTrackTimes(
	segments: KeyboardTrackSegment[],
	mapTime: (time: number) => number,
) {
	for (const segment of segments) {
		rebaseKeys(segment, segment.start, mapTime);
	}
}

export function rippleKeyboardTrack(
	segments: KeyboardTrackSegment[],
	boundary: number,
	shift: number,
) {
	for (const segment of segments) {
		if (segment.end <= boundary) continue;
		rebaseKeys(segment, segment.start, (time) =>
			time >= boundary ? time + shift : time,
		);
	}
}

export function rippleDeleteKeyboardTrack(
	segments: KeyboardTrackSegment[],
	cutStart: number,
	cutEnd: number,
	shift = cutEnd - cutStart,
) {
	for (
		let segmentIndex = segments.length - 1;
		segmentIndex >= 0;
		segmentIndex--
	) {
		const segment = segments[segmentIndex];
		if (segment.end <= cutStart) continue;
		if (segment.start >= cutStart && segment.end <= cutEnd) {
			segments.splice(segmentIndex, 1);
			continue;
		}

		const oldStart = segment.start;
		const retained = (segment.keys ?? []).map((key) => {
			const time = oldStart + key.timeOffset / 1000;
			return time < cutStart || time >= cutEnd;
		});
		const removesKeys = retained.some((keep) => !keep);
		const chars = Array.from(segment.displayText);
		if (removesKeys && chars.length !== (segment.keys?.length ?? 0)) {
			segments.splice(segmentIndex, 1);
			continue;
		}
		if (removesKeys) {
			segment.displayText = chars
				.filter((_, index) => retained[index])
				.join("");
		}

		if (segment.start >= cutEnd) {
			segment.start -= shift;
			segment.end -= shift;
		} else if (segment.start < cutStart && segment.end > cutEnd) {
			segment.end -= shift;
		} else if (segment.start < cutStart) {
			segment.end = cutStart;
		} else {
			segment.start = cutEnd - shift;
			segment.end = Math.max(segment.start, segment.end - shift);
		}

		const newStart = segment.start;
		segment.keys = (segment.keys ?? []).flatMap((key, index) => {
			if (!retained[index]) return [];
			const time = oldStart + key.timeOffset / 1000;
			const mapped = time >= cutEnd ? time - shift : time;
			return [{ ...key, timeOffset: Math.max(0, (mapped - newStart) * 1000) }];
		});

		if (
			segment.end <= segment.start ||
			(removesKeys && segment.keys.length === 0)
		) {
			segments.splice(segmentIndex, 1);
		}
	}
}

export function rebaseKeyboardSegmentAfterTrim(
	segment: KeyboardTrackSegment,
	originalStart: number,
): { keys: KeyPressDisplay[]; displayText: string } | null {
	const keys = segment.keys ?? [];
	if (keys.length === 0) return null;
	// Extending the left edge earlier should let the segment start displaying at
	// the new earlier `segment.start` instead of leaving dead lead time before the
	// first keycap.
	if (segment.start < originalStart - 1e-6) {
		const kept = keys.filter(
			(key) => segment.start + key.timeOffset / 1000 <= segment.end + 1e-6,
		);
		if (kept.length === keys.length) return null;
		const chars = Array.from(segment.displayText);
		const aligned = chars.length === keys.length;
		return {
			keys: kept,
			displayText:
				aligned && kept.length > 0
					? chars.slice(0, kept.length).join("")
					: segment.displayText,
		};
	}
	const chars = Array.from(segment.displayText);
	const aligned = chars.length === keys.length;
	const kept: KeyPressDisplay[] = [];
	let display = "";
	for (let index = 0; index < keys.length; index++) {
		const absolute = originalStart + keys[index].timeOffset / 1000;
		if (absolute < segment.start - 1e-6 || absolute > segment.end + 1e-6)
			continue;
		kept.push({
			...keys[index],
			timeOffset: Math.max(
				0,
				Math.round((absolute - segment.start) * 1_000_000) / 1000,
			),
		});
		if (aligned) display += chars[index];
	}
	// Never wipe displayText when a single-key segment is trimmed inward past its
	// initial timestamp; clearing `keys` lets the renderer anchor it to the new
	// `segment.start`.
	const nextDisplay =
		aligned && kept.length > 0 ? display : segment.displayText;
	const unchanged =
		kept.length === keys.length &&
		kept.every(
			(key, index) => Math.abs(key.timeOffset - keys[index].timeOffset) < 1e-6,
		) &&
		nextDisplay === segment.displayText;
	if (unchanged) return null;
	return { keys: kept, displayText: nextDisplay };
}

export function applyLingerDurationToKeyboardSegments(
	segments: KeyboardTrackSegment[],
	lingerDuration: number,
	totalDuration?: number,
): void {
	const linger = Math.max(0.1, lingerDuration);
	const limit =
		typeof totalDuration === "number" &&
		Number.isFinite(totalDuration) &&
		totalDuration > 0
			? totalDuration
			: Number.POSITIVE_INFINITY;
	for (let i = 0; i < segments.length; i++) {
		const segment = segments[i];
		let maxOffsetSec = 0;
		for (const key of segment.keys ?? []) {
			const offsetSec = key.timeOffset / 1000;
			if (Number.isFinite(offsetSec) && offsetSec > maxOffsetSec) {
				maxOffsetSec = offsetSec;
			}
		}
		const lastKeyTime = segment.start + maxOffsetSec;
		const nextStart =
			i + 1 < segments.length
				? segments[i + 1].start
				: Number.POSITIVE_INFINITY;
		const upper = Math.min(limit, nextStart);
		const minEnd = Math.min(
			upper,
			Math.max(segment.start + 0.1, lastKeyTime + 0.05),
		);
		const nextEnd = Math.max(minEnd, Math.min(upper, lastKeyTime + linger));
		if (Number.isFinite(nextEnd) && nextEnd > segment.start) {
			segment.end = Math.round(nextEnd * 1000) / 1000;
		}
	}
}

export function splitKeyboardSegment(
	segment: KeyboardTrackSegment,
	at: number,
	rightId: string,
): [KeyboardTrackSegment, KeyboardTrackSegment] | null {
	if (!Number.isFinite(at) || at <= segment.start || at >= segment.end) {
		return null;
	}

	const left = structuredClone(segment);
	const right = structuredClone(segment);
	if (!left.id.startsWith("kb-edit-")) left.id = `kb-edit-${left.id}`;
	left.end = at;
	right.id = rightId.startsWith("kb-edit-") ? rightId : `kb-edit-${rightId}`;
	right.start = at;

	if (!segment.keys?.length) return [left, right];

	const chars = Array.from(segment.displayText);
	if (chars.length !== segment.keys.length) return null;

	left.keys = [];
	left.displayText = "";
	right.keys = [];
	right.displayText = "";
	for (let index = 0; index < segment.keys.length; index++) {
		const key = segment.keys[index];
		const absolute = segment.start + key.timeOffset / 1000;
		if (absolute < at) {
			left.keys.push({ ...key });
			left.displayText += chars[index];
		} else {
			right.keys.push({
				...key,
				timeOffset: (absolute - at) * 1000,
			});
			right.displayText += chars[index];
		}
	}

	if (left.keys.length === 0 || right.keys.length === 0) return null;
	return [left, right];
}

export function keyboardTimelineSignature(
	timeline: TimelineSignatureInput | null | undefined,
) {
	if (!timeline) return null;
	const segments = timeline.segments
		.map(
			(segment) =>
				`${segment.start}|${segment.end}|${segment.timescale}|${segment.recordingSegment ?? 0}|${clipGapBefore(segment, timeline.mainTrackGaps)}`,
		)
		.join(",");
	const transitions = (timeline.transitions ?? [])
		.map(
			(transition) =>
				`${transition.segmentIndex}|${transition.type}|${transition.duration}`,
		)
		.join(",");
	const holds = (timeline.textSegments ?? [])
		.filter(
			(segment) => segment.enabled !== false && segment.layout === "fullscreen",
		)
		.map((segment) => `${segment.start}|${segment.end}`)
		.join(",");
	return `${segments}@@${transitions}@@${holds}`;
}

export async function generateForStableKeyboardTimeline<T>(
	getTimelineSignature: () => string | null,
	generate: () => Promise<T>,
	maxAttempts = 2,
): Promise<T | null> {
	for (let attempt = 0; attempt < maxAttempts; attempt++) {
		const signature = getTimelineSignature();
		if (signature === null) return null;
		const result = await generate();
		if (getTimelineSignature() === signature) return result;
	}
	return null;
}
