import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import { resolve, sep } from "node:path";
import { test } from "node:test";
import { chromium } from "playwright";

for (const platform of ["macos", "windows"]) {
	test(`moving across a background ${platform} workspace never requests focus`, async () => {
		const root = resolve("apps/desktop/.output/public");
		assert.ok(
			existsSync(resolve(root, "index.html")),
			"Build the desktop frontend before this test",
		);
		const browser = await chromium.launch({
			headless: true,
			executablePath: process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH,
		});
		try {
			const page = await browser.newPage();
			await page.route("**/*", (route) => {
				const request = route.request();
				const url = new URL(request.url());
				if (url.origin !== "https://workspace.test") return route.abort();
				const file = resolve(
					root,
					request.resourceType() === "document"
						? "index.html"
						: `.${url.pathname}`,
				);
				if (!file.startsWith(root + sep) || !existsSync(file))
					return route.fulfill({ status: 404, body: "" });
				return route.fulfill({ path: file });
			});
			await page.addInitScript((os) => {
				const label = "main";
				window.commandsSeen = [];
				window.__TAURI_OS_PLUGIN_INTERNALS__ = {
					type: os,
					platform: os,
					arch: "aarch64",
					version: "15",
				};
				window.__CAP__ = {};
				window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener() {} };
				window.__TAURI_INTERNALS__ = {
					metadata: { currentWindow: { label }, currentWebview: { label } },
					transformCallback() {
						return 1;
					},
					unregisterCallback() {},
					convertFileSrc() {
						return "about:blank";
					},
					async invoke(cmd, arg) {
						window.commandsSeen.push(cmd);
						switch (cmd) {
							case "get_current_recording":
								return [null];
							case "do_permissions_check":
								return {
									screenRecording: "granted",
									camera: "granted",
									microphone: "granted",
									accessibility: "granted",
								};
							case "plugin:store|get":
								return arg.key === "general_settings"
									? [{ theme: "system", mainWindowAlwaysOnTop: false }, true]
									: [null, false];
							case "plugin:store|load":
							case "plugin:window|scale_factor":
							case "plugin:event|listen":
								return 1;
							case "plugin:window|is_focused":
								return false;
							case "plugin:window|is_visible":
								return true;
							case "plugin:os|type":
								return os;
							case "get_clean_capture_state":
								return { generation: 1, active: false };
							case "get_mobile_status":
							case "get_presentation_setup":
							case "get_presentation_status":
								return { active: false };
							default:
								return cmd.startsWith("list_") ? [] : null;
						}
					},
				};
			}, platform);
			await page.goto("https://workspace.test/");
			await page
				.locator(".jianku-workspace")
				.waitFor({ state: "visible", timeout: 5000 });
			await page.waitForFunction(
				() => window.commandsSeen.includes("reveal_capture_window"),
				null,
				{ timeout: 5000 },
			);
			const unexpected = await page.evaluate(async () => {
				const stage = document.querySelector(".jianku-workspace");
				window.commandsSeen = [];
				for (let i = 0; i < 100; i++) {
					for (const type of [
						"mouseover",
						"mouseenter",
						"mousemove",
						"mouseleave",
						"mouseout",
					])
						stage.dispatchEvent(
							new MouseEvent(type, { bubbles: true, clientX: i, clientY: i }),
						);
				}
				await new Promise((r) => setTimeout(r, 200));
				return window.commandsSeen.filter((cmd) =>
					/set_focus|reveal_capture_window|window\|show|unminimize/.test(cmd),
				);
			});
			assert.deepEqual(unexpected, []);
		} finally {
			await browser.close();
		}
	});
}
