import { unwrap } from "solid-js/store";
import type {
	AudioTrackSegment,
	Camera3DSegment,
	ImageSegment,
	KeyboardTrackSegment,
	MaskSegment,
	SceneSegment,
	ShapeSegment,
	StyleSegment,
	TextSegment,
	TimelineConfiguration,
	ZoomSegment,
} from "~/utils/tauri";

export type CopyableTrackType =
	| "text"
	| "mask"
	| "zoom"
	| "3d"
	| "shape"
	| "image"
	| "style"
	| "audio"
	| "keyboard"
	| "scene";

type TrackArrayKey =
	| "textSegments"
	| "maskSegments"
	| "zoomSegments"
	| "camera3dSegments"
	| "shapeSegments"
	| "imageSegments"
	| "styleSegments"
	| "audioSegments"
	| "keyboardSegments"
	| "sceneSegments";

const TRACK_ARRAY_KEY: Record<CopyableTrackType, TrackArrayKey> = {
	text: "textSegments",
	mask: "maskSegments",
	zoom: "zoomSegments",
	"3d": "camera3dSegments",
	shape: "shapeSegments",
	image: "imageSegments",
	style: "styleSegments",
	audio: "audioSegments",
	keyboard: "keyboardSegments",
	scene: "sceneSegments",
};

const MULTI_LANE_TRACKS = new Set<CopyableTrackType>([
	"text",
	"mask",
	"shape",
	"image",
	"style",
	"audio",
]);

export const TRACK_TYPE_LABELS: Record<CopyableTrackType, string> = {
	text: "文本",
	mask: "遮罩",
	zoom: "缩放",
	"3d": "3D 镜头",
	shape: "图形标注",
	image: "图片",
	style: "样式",
	audio: "音频",
	keyboard: "按键",
	scene: "场景",
};

export type ClipboardSelection = {
	type: string;
	indices?: number[];
} | null;

export type ElementClipboardPayload = {
	type: CopyableTrackType;
	segments: Array<Record<string, unknown>>;
};

export type AttributeClipboardPayload = {
	type: CopyableTrackType;
	sourceDuration: number;
	attributes: Record<string, unknown>;
};

export function isCopyableTrackType(type: string): type is CopyableTrackType {
	return Object.hasOwn(TRACK_ARRAY_KEY, type);
}

function getTrackArray(
	timeline: TimelineConfiguration,
	type: CopyableTrackType,
): Array<Record<string, unknown>> {
	const key = TRACK_ARRAY_KEY[type];
	if (!Array.isArray(timeline[key])) {
		(timeline as Record<string, unknown>)[key] = [];
	}
	return timeline[key] as unknown as Array<Record<string, unknown>>;
}

function sortedUniqueIndices(indices: number[], length: number): number[] {
	return [...new Set(indices)]
		.filter((idx) => Number.isInteger(idx) && idx >= 0 && idx < length)
		.sort((a, b) => a - b);
}

export function copyTimelineElements(
	timeline: TimelineConfiguration | null | undefined,
	selection: ClipboardSelection,
): ElementClipboardPayload | null {
	if (!timeline || !selection || !selection.indices?.length) return null;
	if (!isCopyableTrackType(selection.type)) return null;

	const key = TRACK_ARRAY_KEY[selection.type];
	const list = timeline[key] as unknown as
		| Array<Record<string, unknown>>
		| undefined;
	if (!Array.isArray(list) || list.length === 0) return null;

	const indices = sortedUniqueIndices(selection.indices, list.length);
	if (indices.length === 0) return null;

	const segments = indices
		.map((index) => structuredClone(unwrap(list[index])))
		.sort(
			(a, b) =>
				(Number(a.start) || 0) - (Number(b.start) || 0) ||
				(Number(a.end) || 0) - (Number(b.end) || 0),
		);
	return { type: selection.type, segments };
}

function overlaps(aStart: number, aEnd: number, bStart: number, bEnd: number) {
	return aStart < bEnd - 1e-4 && aEnd > bStart + 1e-4;
}

function findNonOverlappingStart(
	existing: Array<Record<string, unknown>>,
	desiredStart: number,
	duration: number,
	maxDuration: number,
	lane?: number,
): number | null {
	const sameLane =
		lane === undefined
			? existing
			: existing.filter(
					(item) => ((item.track as number | undefined) ?? 0) === lane,
				);
	const intervals = sameLane
		.map((item) => ({
			start: Number(item.start) || 0,
			end: Number(item.end) || 0,
		}))
		.sort((a, b) => a.start - b.start);

	let candidate = Math.max(0, desiredStart);
	const limit = Math.max(candidate + duration, maxDuration);
	let changed = true;
	let guard = 0;
	while (changed && guard < 128) {
		changed = false;
		guard += 1;
		for (const interval of intervals) {
			if (
				overlaps(candidate, candidate + duration, interval.start, interval.end)
			) {
				candidate = interval.end;
				changed = true;
			}
		}
	}
	if (maxDuration > 0 && candidate + Math.min(duration, 0.1) > maxDuration) {
		return null;
	}
	return Math.min(candidate, Math.max(0, limit - Math.min(duration, 0.1)));
}

function findFreeLane(
	existing: Array<Record<string, unknown>>,
	start: number,
	end: number,
	preferredLane: number,
): number {
	const occupied = new Set<number>();
	for (const item of existing) {
		if (overlaps(start, end, Number(item.start) || 0, Number(item.end) || 0)) {
			occupied.add(Number(item.track) || 0);
		}
	}
	if (!occupied.has(preferredLane)) return preferredLane;
	let lane = 0;
	while (occupied.has(lane)) lane++;
	return lane;
}

let pasteCounter = 0;

export function pasteTimelineElements(
	timeline: TimelineConfiguration,
	payload: ElementClipboardPayload,
	playhead: number,
	totalDuration: number,
): { type: CopyableTrackType; indices: number[] } | null {
	if (!payload.segments.length) return null;
	const list = getTrackArray(timeline, payload.type);
	const baseStart = Math.min(
		...payload.segments.map((seg) => Number(seg.start) || 0),
	);
	const anchor = Number.isFinite(playhead) ? Math.max(0, playhead) : 0;
	const limit =
		Number.isFinite(totalDuration) && totalDuration > 0
			? totalDuration
			: Number.POSITIVE_INFINITY;
	const isMultiLane = MULTI_LANE_TRACKS.has(payload.type);

	const pastedRecords: Array<Record<string, unknown>> = [];
	for (const raw of payload.segments) {
		const clone = structuredClone(raw);
		const origStart = Number(clone.start) || 0;
		const origEnd = Number(clone.end) || origStart + 1;
		const duration = Math.max(0.1, origEnd - origStart);
		const relOffset = Math.max(0, origStart - baseStart);
		let targetStart = anchor + relOffset;

		if ("attachment" in clone) {
			clone.attachment = null;
		}
		if ("sourceSlices" in clone) {
			clone.sourceSlices = [];
		}
		if (typeof clone.id === "string") {
			pasteCounter += 1;
			clone.id = `${clone.id}-copy-${Date.now()}-${pasteCounter}`;
		}

		if (isMultiLane) {
			if (Number.isFinite(limit) && targetStart + 0.1 > limit) {
				targetStart = Math.max(0, limit - duration);
			}
			const targetEnd = Number.isFinite(limit)
				? Math.min(limit, targetStart + duration)
				: targetStart + duration;
			if (targetEnd <= targetStart + 0.05) continue;
			const preferredLane = Math.max(
				0,
				Math.floor((clone.track as number | undefined) ?? 0),
			);
			const lane = findFreeLane(
				[...list, ...pastedRecords],
				targetStart,
				targetEnd,
				preferredLane,
			);
			clone.start = Math.round(targetStart * 1000) / 1000;
			clone.end = Math.round(targetEnd * 1000) / 1000;
			clone.track = lane;
			pastedRecords.push(clone);
		} else {
			const combined = [...list, ...pastedRecords];
			const slot = findNonOverlappingStart(
				combined,
				targetStart,
				duration,
				Number.isFinite(limit) ? limit : 0,
			);
			if (slot === null) continue;
			const targetEnd = Number.isFinite(limit)
				? Math.min(limit, slot + duration)
				: slot + duration;
			if (targetEnd <= slot + 0.05) continue;
			clone.start = Math.round(slot * 1000) / 1000;
			clone.end = Math.round(targetEnd * 1000) / 1000;
			pastedRecords.push(clone);
		}
	}

	if (pastedRecords.length === 0) return null;

	const insertedSet = new Set(pastedRecords);
	list.push(...pastedRecords);
	list.sort((a, b) => (Number(a.start) || 0) - (Number(b.start) || 0));

	const indices: number[] = [];
	for (let i = 0; i < list.length; i += 1) {
		if (insertedSet.has(unwrap(list[i]))) indices.push(i);
	}
	return { type: payload.type, indices };
}

const EXCLUDED_ATTRIBUTE_KEYS: Record<
	CopyableTrackType,
	ReadonlySet<string>
> = {
	text: new Set(["start", "end", "attachment", "track", "content"]),
	mask: new Set(["start", "end", "attachment", "track"]),
	zoom: new Set(["start", "end", "attachment", "sourceSlices"]),
	"3d": new Set(["start", "end", "attachment"]),
	shape: new Set(["start", "end", "track", "number"]),
	image: new Set(["start", "end", "attachment", "track", "path", "name"]),
	style: new Set(["start", "end", "attachment", "track", "name"]),
	audio: new Set([
		"start",
		"end",
		"attachment",
		"track",
		"path",
		"name",
		"trimStart",
	]),
	keyboard: new Set(["id", "start", "end", "displayText", "keys"]),
	scene: new Set(["start", "end", "attachment"]),
};

export function copyTimelineAttributes(
	timeline: TimelineConfiguration | null | undefined,
	selection: ClipboardSelection,
): AttributeClipboardPayload | null {
	if (!timeline || !selection || !selection.indices?.length) return null;
	if (!isCopyableTrackType(selection.type)) return null;

	const key = TRACK_ARRAY_KEY[selection.type];
	const list = timeline[key] as unknown as
		| Array<Record<string, unknown>>
		| undefined;
	if (!Array.isArray(list) || list.length === 0) return null;

	const indices = sortedUniqueIndices(selection.indices, list.length);
	if (indices.length === 0) return null;

	const source = unwrap(list[indices[0]]);
	const excluded = EXCLUDED_ATTRIBUTE_KEYS[selection.type];
	const attributes: Record<string, unknown> = {};
	for (const [k, v] of Object.entries(source)) {
		if (excluded.has(k)) continue;
		attributes[k] = structuredClone(v);
	}
	const sourceDuration = Math.max(
		0.05,
		(Number(source.end) || 0) - (Number(source.start) || 0),
	);
	return { type: selection.type, sourceDuration, attributes };
}

function rescaleTimedKeyframes<T extends { time: number }>(
	keyframes: T[] | undefined,
	sourceDuration: number,
	targetDuration: number,
): T[] | undefined {
	if (!Array.isArray(keyframes) || keyframes.length === 0) return keyframes;
	const scale = sourceDuration > 1e-4 ? targetDuration / sourceDuration : 1;
	return keyframes.map((kf) => ({
		...kf,
		time: Math.round(Math.max(0, kf.time * scale) * 1000) / 1000,
	}));
}

export function pasteTimelineAttributes(
	timeline: TimelineConfiguration,
	payload: AttributeClipboardPayload,
	selection: ClipboardSelection,
): {
	appliedCount: number;
	mismatch?: { from: CopyableTrackType; to: string };
} {
	if (!selection || !selection.indices?.length) {
		return { appliedCount: 0 };
	}
	if (selection.type !== payload.type) {
		return {
			appliedCount: 0,
			mismatch: { from: payload.type, to: selection.type },
		};
	}

	const list = getTrackArray(timeline, payload.type);
	const indices = sortedUniqueIndices(selection.indices, list.length);
	if (indices.length === 0) return { appliedCount: 0 };

	for (const index of indices) {
		const target = list[index];
		const targetDuration = Math.max(
			0.05,
			(Number(target.end) || 0) - (Number(target.start) || 0),
		);
		const clonedAttrs = structuredClone(payload.attributes);

		if (payload.type === "mask" && clonedAttrs.keyframes) {
			const kf = clonedAttrs.keyframes as MaskSegment["keyframes"];
			if (kf) {
				kf.position = rescaleTimedKeyframes(
					kf.position,
					payload.sourceDuration,
					targetDuration,
				);
				kf.size = rescaleTimedKeyframes(
					kf.size,
					payload.sourceDuration,
					targetDuration,
				);
				kf.intensity = rescaleTimedKeyframes(
					kf.intensity,
					payload.sourceDuration,
					targetDuration,
				);
			}
		} else if (payload.type === "3d" && clonedAttrs.tracks) {
			const tracks = clonedAttrs.tracks as Record<
				string,
				Array<{ time: number }> | undefined
			>;
			for (const trackKey of Object.keys(tracks)) {
				const arr = tracks[trackKey];
				if (Array.isArray(arr)) {
					tracks[trackKey] =
						rescaleTimedKeyframes(
							arr,
							payload.sourceDuration,
							targetDuration,
						) ?? arr;
				}
			}
		}

		Object.assign(target, clonedAttrs);
	}

	return { appliedCount: indices.length };
}

export type _EnsureAllSegmentTypesCovered =
	| TextSegment
	| MaskSegment
	| ZoomSegment
	| Camera3DSegment
	| ShapeSegment
	| ImageSegment
	| StyleSegment
	| AudioTrackSegment
	| KeyboardTrackSegment
	| SceneSegment;
