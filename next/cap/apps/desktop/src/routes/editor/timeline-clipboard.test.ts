import { createStore, produce } from "solid-js/store";
import { describe, expect, it } from "vitest";
import type { TimelineConfiguration } from "~/utils/tauri";
import {
	copyTimelineAttributes,
	copyTimelineElements,
	pasteTimelineAttributes,
	pasteTimelineElements,
} from "./timeline-clipboard";

function makeTimeline(): TimelineConfiguration {
	return {
		segments: [{ start: 0, end: 20, timescale: 1 }],
		transitions: [],
		zoomSegments: [
			{
				start: 1,
				end: 3,
				amount: 2.2,
				mode: "auto",
				instantAnimation: false,
			},
			{
				start: 8,
				end: 10,
				amount: 1.5,
				mode: { manual: { x: 0.2, y: 0.3 } },
				instantAnimation: false,
			},
		],
		styleSegments: [],
		imageSegments: [],
		shapeSegments: [],
		textSegments: [
			{
				start: 1,
				end: 3,
				track: 0,
				content: "标题 A",
				color: "#FF0000",
				fontSize: 48,
				fontWeight: 700,
			},
			{
				start: 5,
				end: 8,
				track: 0,
				content: "标题 B",
				color: "#FFFFFF",
				fontSize: 28,
				fontWeight: 400,
			},
		],
		maskSegments: [
			{
				start: 2,
				end: 5,
				track: 0,
				maskType: "sensitive",
				center: { x: 0.4, y: 0.5 },
				size: { x: 0.3, y: 0.2 },
				feather: 14,
				pixelation: 24,
				keyframes: {
					position: [
						{ time: 0, x: 0.4, y: 0.5 },
						{ time: 3, x: 0.6, y: 0.5 },
					],
				},
			},
			{
				start: 10,
				end: 16,
				track: 0,
				maskType: "highlight",
				center: { x: 0.1, y: 0.1 },
				size: { x: 0.1, y: 0.1 },
				feather: 2,
				pixelation: 4,
			},
		],
	};
}

describe("timeline clipboard", () => {
	it("copies and pastes text elements onto a free lane when playhead collides", () => {
		const timeline = makeTimeline();
		const copied = copyTimelineElements(timeline, {
			type: "text",
			indices: [0],
		});
		if (!copied) throw new Error("copy failed");
		const pasted = pasteTimelineElements(timeline, copied, 2, 20);
		if (!pasted) throw new Error("paste failed");
		expect(pasted.type).toBe("text");
		expect(pasted.indices).toHaveLength(1);
		expect(timeline.textSegments).toHaveLength(3);
		if (!timeline.textSegments) throw new Error("missing text");
		const created = timeline.textSegments[pasted.indices[0]];
		expect(created.start).toBeCloseTo(2);
		expect(created.end).toBeCloseTo(4);
		expect(created.track).toBe(1);
		expect(created.content).toBe("标题 A");
	});

	it("pastes zoom elements into the next non-overlapping slot on single-lane tracks", () => {
		const timeline = makeTimeline();
		const copied = copyTimelineElements(timeline, {
			type: "zoom",
			indices: [0],
		});
		if (!copied) throw new Error("copy failed");
		const pasted = pasteTimelineElements(timeline, copied, 1.5, 20);
		if (!pasted) throw new Error("paste failed");
		expect(timeline.zoomSegments).toHaveLength(3);
		const created = timeline.zoomSegments[pasted.indices[0]];
		expect(created.start).toBeCloseTo(3);
		expect(created.end).toBeCloseTo(5);
		expect(created.amount).toBe(2.2);
	});

	it("copies and pastes text attributes without overwriting target content or timing", () => {
		const timeline = makeTimeline();
		const attrs = copyTimelineAttributes(timeline, {
			type: "text",
			indices: [0],
		});

		if (!attrs) throw new Error("attribute copy failed");
		const result = pasteTimelineAttributes(timeline, attrs, {
			type: "text",
			indices: [1],
		});
		expect(result.appliedCount).toBe(1);
		const target = timeline.textSegments?.[1];
		if (!target) throw new Error("missing target");
		expect(target.content).toBe("标题 B");
		expect(target.start).toBe(5);
		expect(target.end).toBe(8);
		expect(target.color).toBe("#FF0000");
		expect(target.fontSize).toBe(48);
		expect(target.fontWeight).toBe(700);
	});

	it("copies and pastes mask attributes and rescales keyframes proportionally to target duration", () => {
		const timeline = makeTimeline();
		const attrs = copyTimelineAttributes(timeline, {
			type: "mask",
			indices: [0],
		});
		if (!attrs) throw new Error("attribute copy failed");
		const result = pasteTimelineAttributes(timeline, attrs, {
			type: "mask",
			indices: [1],
		});
		expect(result.appliedCount).toBe(1);
		const target = timeline.maskSegments?.[1];
		if (!target) throw new Error("missing target");
		expect(target.start).toBe(10);
		expect(target.end).toBe(16);
		expect(target.maskType).toBe("sensitive");
		expect(target.feather).toBe(14);
		expect(target.pixelation).toBe(24);
		expect(target.keyframes?.position?.[1].time).toBeCloseTo(6);
	});

	it("reports mismatch when pasting attributes across different track types", () => {
		const timeline = makeTimeline();
		const attrs = copyTimelineAttributes(timeline, {
			type: "text",
			indices: [0],
		});
		if (!attrs) throw new Error("attribute copy failed");
		const result = pasteTimelineAttributes(timeline, attrs, {
			type: "mask",
			indices: [0],
		});
		expect(result.appliedCount).toBe(0);
		expect(result.mismatch).toEqual({ from: "text", to: "mask" });
	});
});

it("copies nested store values and selects the sorted paste in a draft", () => {
	const [timeline, setTimeline] = createStore(makeTimeline());
	const selection = { type: "mask", indices: [0] };
	const elements = copyTimelineElements(timeline, selection);
	const attrs = copyTimelineAttributes(timeline, selection);
	expect(attrs?.attributes.center).toEqual({ x: 0.4, y: 0.5 });
	if (!elements) throw new Error("copy failed");
	setTimeline(
		produce((draft) => {
			const paste = pasteTimelineElements(draft, elements, 6, 20);
			expect(paste?.indices).toEqual([1]);
		}),
	);
	expect(timeline.maskSegments?.[1].start).toBe(6);
	expect(timeline.maskSegments?.[1].center).not.toBe(
		timeline.maskSegments?.[0].center,
	);
});
it("finds a free lane even when the first 32 are occupied", () => {
	const timeline = makeTimeline();
	timeline.textSegments = Array.from({ length: 32 }, (_, track) => ({
		track,
		start: 1,
		end: 3,
	}));
	const copy = copyTimelineElements(timeline, { type: "text", indices: [0] });
	if (!copy) throw new Error("copy failed");
	const pasted = pasteTimelineElements(timeline, copy, 1, 20);
	expect(timeline.textSegments[pasted?.indices[0] ?? -1]?.track).toBe(32);
});
