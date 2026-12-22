import { expect, it } from "vitest";
import en from "~/i18n/en.json";
import { isReservedEditorStroke, keyStroke } from "~/utils/editor-keymap";
import type { TimelineConfiguration } from "~/utils/tauri";
import { cameraCurveOption, ZOOM_EASING_OPTIONS } from "./motion-curves";
import { filmstripSampleTime } from "./Timeline/filmstrip-time";
import {
	overlayBoundaryTargets,
	snapSplitTime,
} from "./Timeline/split-snapping";
import { MOTION_EASINGS } from "./three-d";
import { TRACK_TYPE_LABELS } from "./timeline-clipboard";

it("keeps filmstrip requests inside short cuts and reuses valid buckets", () => {
	expect(filmstripSampleTime(1.2, 1.1, 1.3)).toBe(1.2);
	expect(filmstripSampleTime(1.375, 1.3, 1.45)).toBe(1.375);
	expect(filmstripSampleTime(1.45, 1, 1.5)).toBe(1.45);
	expect(filmstripSampleTime(2.05, 0, 4)).toBe(2);
});
it("includes shape edges while excluding the dragged shape", () => {
	const shape = { start: 2, end: 4 };
	const timeline = { shapeSegments: [shape] } as TimelineConfiguration;
	expect(overlayBoundaryTargets(timeline, shape)).toEqual([]);
	expect(snapSplitTime(2.01, 0, 10, 0.07, timeline, 8).time).toBe(2);
});
it("reserves clipboard shortcuts and their attribute variants", () => {
	for (const mod of [{ meta: true }, { ctrl: true }])
		for (const code of ["KeyC", "KeyV"])
			for (const shift of [true, false]) {
				expect(isReservedEditorStroke(keyStroke(code, { ...mod, shift }))).toBe(
					true,
				);
			}
	expect(isReservedEditorStroke(keyStroke("KeyC"))).toBe(false);
});
it("covers camera and zoom previews and translated clipboard labels", () => {
	for (const { id } of MOTION_EASINGS) {
		const option = cameraCurveOption(id);
		expect(option.id).toBe(id);
		expect(option.svgPath).toBeTruthy();
	}
	for (const key of [
		...ZOOM_EASING_OPTIONS.map((o) => o.label),
		...Object.values(TRACK_TYPE_LABELS),
	])
		expect(Object.hasOwn(en, key)).toBe(true);
});
