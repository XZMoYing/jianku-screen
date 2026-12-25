import { render } from "solid-js/web";
import { expect, it, vi } from "vitest";
import { HotkeySettings } from "~/routes/(window-chrome)/settings/hotkeys";
import { editorKeymapStore } from "~/store";

vi.mock("@tauri-apps/plugin-os", () => ({ type: () => "macos" }));
vi.mock("~/utils/tauri", () => ({ commands: { setHotkey: vi.fn() } }));
vi.mock("~/store", async () => {
	const { editorKeymapDefaults } = await import("~/utils/editor-keymap");
	return {
		hotkeysStore: { get: async () => null },
		editorKeymapStore: {
			createQuery: () => ({ data: editorKeymapDefaults, refetch: vi.fn() }),
			set: vi.fn(),
		},
		languageStore: {},
	};
});
it("opens the wizard with Final Cut Pro and exposes screenshot actions before custom bindings", async () => {
	vi.stubGlobal(
		"ResizeObserver",
		class {
			observe() {}
			disconnect() {}
			unobserve() {}
		},
	);
	const host = document.createElement("div");
	document.body.append(host);
	const dispose = render(() => <HotkeySettings wizard />, host);
	try {
		await vi.waitFor(() => expect(host.textContent).toContain("截取指定区域"));
		for (const action of ["截取当前显示器", "截取当前窗口"])
			expect(host.textContent).toContain(action);
		const buttons = [...host.querySelectorAll("button")];
		expect(
			buttons
				.find((b) => b.textContent === "Final Cut Pro")
				?.getAttribute("aria-pressed"),
		).toBe("true");
		const expand = buttons.find((b) => b.textContent === "自定义键位");
		expect(expand?.getAttribute("aria-expanded")).toBe("false");
		expand?.click();
		expect(expand?.getAttribute("aria-expanded")).toBe("true");
		buttons.find((b) => b.textContent === "原有键位")?.click();
		expect(editorKeymapStore.set).toHaveBeenCalledWith({ preset: "legacy" });
	} finally {
		dispose();
		host.remove();
		vi.unstubAllGlobals();
	}
});
