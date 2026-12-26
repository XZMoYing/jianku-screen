import { describe, expect, it } from "vitest";
import {
	computeOnboardingCardBounds,
	createWelcomeSync,
	crossfadeGains,
	WELCOME_CROSSFADE_MS,
	WELCOME_HANDOFF_SEC,
	WELCOME_OUTRO_START_SEC,
} from "./welcome-film";

describe("welcome-film helpers", () => {
	it("computes centered onboarding bounds matching macOS monitor geometry", () => {
		const bounds = computeOnboardingCardBounds(3024, 1964, 2, 0, 0);
		expect(bounds.width).toBe(877);
		expect(bounds.height).toBe(690);
		expect(bounds.x).toBe(Math.round((1512 - 877) / 2));
		expect(bounds.y).toBe(Math.round((982 - 690) / 2));
	});

	it("clamps card bounds on large external 4K displays", () => {
		const bounds = computeOnboardingCardBounds(3840, 2160, 1, 100, 50);
		expect(bounds.width).toBe(1080);
		expect(bounds.height).toBe(778);
		expect(bounds.x).toBe(100 + Math.round((3840 - 1080) / 2));
		expect(bounds.y).toBe(50 + Math.round((2160 - 778) / 2));
	});

	it("locks handoff and outro start to exact 1:00.020 D-Major bar resolution", () => {
		expect(WELCOME_HANDOFF_SEC).toBe(60.02);
		expect(WELCOME_OUTRO_START_SEC).toBe(60.02);
		expect(WELCOME_CROSSFADE_MS).toBeGreaterThanOrEqual(400);
	});

	it("computes equal-power crossfade gains", () => {
		const start = crossfadeGains(0);
		expect(start.from).toBeCloseTo(1, 5);
		expect(start.to).toBeCloseTo(0, 5);
		const mid = crossfadeGains(0.5);
		expect(mid.from * mid.from + mid.to * mid.to).toBeCloseTo(1, 5);
		const end = crossfadeGains(1);
		expect(end.from).toBeCloseTo(0, 5);
		expect(end.to).toBeCloseTo(1, 5);
	});
});

describe("welcome playback drift", () => {
	function fixture() {
		const video = {
			currentTime: 1,
			playbackRate: 1,
			paused: false,
			seeking: false,
			readyState: 4,
		} as HTMLVideoElement;
		const audio = {
			currentTime: 1.09,
			paused: false,
			readyState: 4,
		} as HTMLAudioElement;
		return { video, audio, sync: createWelcomeSync() };
	}
	it("corrects small clock differences without decoding a new GOP", () => {
		const { video, audio, sync } = fixture();
		for (let t = 0; t < 10000; t += 200) sync(video, audio, t);
		expect(video.currentTime).toBe(1);
		expect(video.playbackRate).toBeGreaterThan(1);
		audio.currentTime = 0.9;
		sync(video, audio, 10200);
		expect(video.playbackRate).toBeLessThan(1);
		audio.currentTime = 1.02;
		sync(video, audio, 10400);
		expect(video.playbackRate).toBe(1);
	});
	it("limits seeks to persistent large drift and never seeks while buffering", () => {
		const { video, audio, sync } = fixture();
		audio.currentTime = 2;
		for (let t = 0; t < 600; t += 200) sync(video, audio, t);
		expect(video.currentTime).toBe(1);
		sync(video, audio, 600);
		expect(video.currentTime).toBe(2);
		audio.currentTime = 4;
		for (let t = 800; t < 4600; t += 200) sync(video, audio, t);
		expect(video.currentTime).toBe(2);
		Object.assign(video, { seeking: true });
		sync(video, audio, 5000);
		Object.assign(video, { readyState: 1, seeking: false });
		sync(video, audio, 6000);
		expect(video.currentTime).toBe(2);
		expect(video.playbackRate).toBe(1);
	});
});
