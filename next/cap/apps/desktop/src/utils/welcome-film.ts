export const WELCOME_FILM_SEEN_KEY = "jianku_welcome_film_seen_v1";
export const WELCOME_REPLAY_KEY = "jianku_welcome_replay_v1";
export const WELCOME_REPLAY_EVENT = "jianku-replay-welcome";
export const WELCOME_HANDOFF_SEC = 60.02;
export const WELCOME_OUTRO_START_SEC = 60.02;
export const WELCOME_CROSSFADE_MS = 750;
export const WELCOME_VIDEO_RESOURCE = "assets/welcome/welcome-film-60s.mp4";
export const WELCOME_AUDIO_RESOURCE = "assets/welcome/welcome-audio-93s.m4a";

export function crossfadeGains(progress: number): { from: number; to: number } {
	const t = Math.max(0, Math.min(1, Number.isFinite(progress) ? progress : 1));
	const theta = t * Math.PI * 0.5;
	return {
		from: Math.cos(theta),
		to: Math.sin(theta),
	};
}

export interface OnboardingCardBounds {
	width: number;
	height: number;
	x: number;
	y: number;
}

export function prefersReducedMotion(): boolean {
	if (typeof window === "undefined" || !window.matchMedia) return false;
	return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

export function requestWelcomeReplay(): void {
	try {
		window.localStorage.setItem(WELCOME_REPLAY_KEY, "1");
	} catch {}
}

export function consumeWelcomeReplayRequest(): boolean {
	try {
		const requested = window.localStorage.getItem(WELCOME_REPLAY_KEY) === "1";
		if (requested) window.localStorage.removeItem(WELCOME_REPLAY_KEY);
		return requested;
	} catch {
		return false;
	}
}

export function hasSeenWelcomeFilm(): boolean {
	try {
		return window.localStorage.getItem(WELCOME_FILM_SEEN_KEY) === "1";
	} catch {
		return false;
	}
}

export function markWelcomeFilmSeen(): void {
	try {
		window.localStorage.setItem(WELCOME_FILM_SEEN_KEY, "1");
	} catch {}
}

export function shouldPlayWelcomeFilm(): { play: boolean; isReplay: boolean } {
	const isReplay = consumeWelcomeReplayRequest();
	if (isReplay) return { play: true, isReplay: true };
	if (prefersReducedMotion()) return { play: false, isReplay: false };
	return { play: !hasSeenWelcomeFilm(), isReplay: false };
}

export function computeOnboardingCardBounds(
	monitorWidthPx: number,
	monitorHeightPx: number,
	scaleFactor: number,
	monitorXPx: number,
	monitorYPx: number,
): OnboardingCardBounds {
	const scale = scaleFactor > 0 ? scaleFactor : 1;
	const monW = monitorWidthPx / scale;
	const monH = monitorHeightPx / scale;
	const monX = monitorXPx / scale;
	const monY = monitorYPx / scale;
	const width = Math.round(Math.min(1080, Math.max(860, monW * 0.58)));
	const height = Math.round(Math.min(780, Math.max(690, width * 0.72)));
	return {
		width,
		height,
		x: Math.round(monX + (monW - width) / 2),
		y: Math.round(monY + (monH - height) / 2),
	};
}

export function createWelcomeSync() {
	let largeDriftSince: number | undefined;
	let nextSeek = 0;
	return (
		video: HTMLVideoElement,
		audio: HTMLAudioElement | undefined,
		now: number,
	) => {
		if (
			!audio ||
			audio.paused ||
			audio.currentTime <= 0 ||
			video.paused ||
			video.seeking ||
			video.readyState < 2 ||
			audio.readyState < 2 ||
			audio.currentTime > WELCOME_HANDOFF_SEC - 0.35
		) {
			largeDriftSince = undefined;
			if (video.playbackRate !== 1) video.playbackRate = 1;
			return;
		}
		const drift = audio.currentTime - video.currentTime;
		const gap = Math.abs(drift);
		if (gap > 0.45) {
			largeDriftSince ??= now;
			if (now - largeDriftSince >= 600 && now >= nextSeek) {
				video.playbackRate = 1;
				video.currentTime = audio.currentTime;
				nextSeek = now + 4000;
				largeDriftSince = undefined;
				return;
			}
		} else largeDriftSince = undefined;
		const rate = gap < 0.045 ? 1 : 1 + Math.sign(drift) * 0.035;
		if (video.playbackRate !== rate) video.playbackRate = rate;
	};
}
