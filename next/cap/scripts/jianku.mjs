import { spawnSync } from "node:child_process";
import {
	copyFileSync,
	existsSync,
	mkdirSync,
	readdirSync,
	unlinkSync,
	writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { jiankuBuildConfiguration } from "./jianku-config.mjs";
import { packageMacDmg } from "./jianku-dmg.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const desktop = path.join(root, "apps/desktop");
const profile = process.argv[2] === "release" ? "release" : "debug";
const environment = {
	...process.env,
	PATH: [path.join(homedir(), ".cargo/bin"), process.env.PATH].join(
		path.delimiter,
	),
	VITE_SERVER_URL: "http://127.0.0.1:9",
	CAP_GPUI_DEV: "0",
};

for (const key of [
	"VITE_OPENPANEL_CLIENT_ID",
	"VITE_OPENPANEL_API_URL",
	"CAP_DESKTOP_SENTRY_URL",
]) {
	delete environment[key];
}

function parseTargetOption(args) {
	for (let i = 0; i < args.length; i += 1) {
		const arg = args[i];
		if (arg === "--target") {
			const value = args[i + 1];
			if (!value || value.startsWith("--")) {
				throw new Error("缺少 --target 目标三元组参数");
			}
			return value;
		}
		if (arg.startsWith("--target=")) {
			const value = arg.slice("--target=".length);
			if (!value) throw new Error("缺少 --target 目标三元组参数");
			return value;
		}
	}
	return null;
}

const explicitTarget = parseTargetOption(process.argv.slice(3));

function run(command, args, cwd = root, timeout, extraEnv = undefined) {
	const result = spawnSync(command, args, {
		cwd,
		env: extraEnv ? { ...environment, ...extraEnv } : environment,
		stdio: "inherit",
		shell: process.platform === "win32" && command === "bun",
		timeout,
	});
	if (result.error) throw result.error;
	if (result.status !== 0) process.exit(result.status ?? 1);
}

function checkNativeTools() {
	if (process.platform !== "darwin") return;
	if (!environment.DEVELOPER_DIR) {
		for (const name of ["Xcode.app", "Xcode_16.2.app", "Xcode-16.2.app"]) {
			const developer = path.join("/Applications", name, "Contents/Developer");
			if (existsSync(path.join(developer, "usr/bin/xcodebuild"))) {
				environment.DEVELOPER_DIR = developer;
				break;
			}
		}
	}
	const result = spawnSync("xcodebuild", ["-version"], {
		env: environment,
		encoding: "utf8",
	});
	if (result.status !== 0) {
		console.error(
			"原生构建需要完整 Xcode。macOS 14.7 可安装 Xcode 16.2；安装后可使用 DEVELOPER_DIR 指定其 Contents/Developer 目录。苹果下载需要本人登录 Apple 账户。已有 Qt 版本不受影响。",
		);
		process.exit(2);
	}
}

function prepareEnvironment() {
	const envPath = path.join(root, ".env");
	if (!existsSync(envPath)) {
		writeFileSync(
			envPath,
			"NODE_ENV=development\nVITE_SERVER_URL=http://127.0.0.1:9\nRUST_BACKTRACE=1\nCAP_GPUI_DEV=0\n",
		);
	}
}

function buildSidecars() {
	if (
		process.platform === "darwin" &&
		(!explicitTarget || explicitTarget.endsWith("apple-darwin"))
	) {
		run("node", ["scripts/build-android-capture.mjs"]);
	}
	run("cargo", [
		"build",
		"--locked",
		"-p",
		"cap-muxer",
		"-p",
		"cap",
		...(explicitTarget ? ["--target", explicitTarget] : []),
		...(profile === "release" ? ["--release"] : []),
	]);
	const host = spawnSync("rustc", ["-vV"], {
		env: environment,
		encoding: "utf8",
	});
	if (host.status !== 0) throw new Error("无法读取 Rust 主机目标");
	const hostTriple = host.stdout.match(/^host:\s*(.+)$/m)?.[1]?.trim();
	if (!hostTriple) throw new Error("Rust 主机目标缺失");
	const triple = explicitTarget ?? hostTriple;
	const extension = triple.includes("windows") ? ".exe" : "";
	const builtDir = explicitTarget
		? path.join(root, "target", explicitTarget, profile)
		: path.join(root, "target", profile);
	const binaries = path.join(desktop, "src-tauri/binaries");
	mkdirSync(binaries, { recursive: true });
	for (const [source, target] of [
		["cap-muxer", "cap-muxer"],
		["cap", "cap-cli"],
		["cap", "cap-exporter"],
	]) {
		copyFileSync(
			path.join(builtDir, source + extension),
			path.join(binaries, `${target}-${triple}${extension}`),
		);
	}
	if (process.platform === "darwin" && triple.endsWith("apple-darwin")) {
		run("xcrun", [
			"swiftc",
			"-O",
			"-target",
			`${triple.startsWith("aarch64") ? "arm64" : "x86_64"}-apple-macosx12.3`,
			"scripts/ios-device-capture.swift",
			"-o",
			path.join(binaries, `jianku-device-capture-${triple}`),
			"-framework",
			"AVFoundation",
			"-framework",
			"CoreMediaIO",
			"-framework",
			"AppKit",
			"-Xlinker",
			"-sectcreate",
			"-Xlinker",
			"__TEXT",
			"-Xlinker",
			"__info_plist",
			"-Xlinker",
			"scripts/ios-device-capture.plist",
		]);
	}
	run(
		"node",
		["scripts/prepare.js", ...(profile === "release" ? ["--release"] : [])],
		desktop,
		undefined,
		{ RUST_TARGET_TRIPLE: triple },
	);
}

function removeSigningTemps(directory) {
	for (const entry of readdirSync(directory, { withFileTypes: true })) {
		const target = path.join(directory, entry.name);
		if (entry.isDirectory()) removeSigningTemps(target);
		else if (entry.name.endsWith(".cstemp")) unlinkSync(target);
	}
}

function nestedFrameworks(directory) {
	const frameworks = [];
	for (const entry of readdirSync(directory, { withFileTypes: true })) {
		if (!entry.isDirectory()) continue;
		const target = path.join(directory, entry.name);
		frameworks.push(...nestedFrameworks(target));
		if (entry.name.endsWith(".framework")) frameworks.push(target);
	}
	return frameworks;
}

function signMacBundle() {
	if (process.platform !== "darwin") return;
	const loginKeychain = path.join(
		homedir(),
		"Library/Keychains/login.keychain-db",
	);
	const loginIdentities = existsSync(loginKeychain)
		? spawnSync(
				"security",
				["find-identity", "-p", "codesigning", loginKeychain],
				{
					env: environment,
					encoding: "utf8",
				},
			)
		: null;
	const localSignMatch =
		loginIdentities?.status === 0
			? loginIdentities.stdout.match(/([0-9A-F]{40})\s+"JiankuLocalSign"/)
			: null;
	const identity =
		environment.APPLE_SIGNING_IDENTITY ??
		(localSignMatch ? localSignMatch[1] : "-");
	const keychain =
		environment.JIANKU_SIGNING_KEYCHAIN ??
		(localSignMatch && identity === localSignMatch[1]
			? loginKeychain
			: undefined);
	const app = path.join(
		root,
		"target",
		...(explicitTarget ? [explicitTarget] : []),
		profile,
		"bundle/macos/Jianku Screen Next.app",
	);
	const signTarget = (target, extraArgs = []) => {
		run(
			"codesign",
			[
				"--force",
				"--sign",
				identity,
				...(keychain ? ["--keychain", keychain] : []),
				...extraArgs,
				target,
			],
			root,
			60_000,
		);
	};
	// Sign nested dylibs, framework containers, sidecars, and main app inside-out.
	removeSigningTemps(app);
	const frameworksDir = path.join(app, "Contents/Frameworks");
	if (existsSync(frameworksDir)) {
		const walkDylibs = (dir) => {
			for (const entry of readdirSync(dir, { withFileTypes: true })) {
				const full = path.join(dir, entry.name);
				if (entry.isDirectory()) walkDylibs(full);
				else if (entry.isFile() && entry.name.endsWith(".dylib")) {
					signTarget(full);
				}
			}
		};
		walkDylibs(frameworksDir);
	}
	for (const framework of nestedFrameworks(app)) {
		signTarget(framework);
	}
	for (const bin of [
		"cap-muxer",
		"cap-exporter",
		"cap-cli",
		"jianku-android-capture",
	]) {
		const binPath = path.join(app, "Contents/MacOS", bin);
		if (existsSync(binPath)) signTarget(binPath);
	}
	const deviceCapture = path.join(app, "Contents/MacOS/jianku-device-capture");
	if (existsSync(deviceCapture)) {
		signTarget(deviceCapture, [
			"--identifier",
			"com.jianku.screen.next.devicecapture",
		]);
	}
	const entitlements = path.join(desktop, "src-tauri/Entitlements.plist");
	const mainBin = path.join(app, "Contents/MacOS/Jianku Screen Next");
	if (existsSync(mainBin)) {
		signTarget(mainBin, ["--entitlements", entitlements]);
	}
	signTarget(app, [
		"--identifier",
		"com.jianku.screen.next",
		"--entitlements",
		entitlements,
	]);
	run("codesign", ["--verify", "--deep", "--strict", app]);
}

function main() {
	const command = process.argv[2];
	if (
		![
			"setup",
			"frontend",
			"check",
			"build",
			"release",
			"sign",
			"dmg",
			"config",
		].includes(command)
	) {
		throw new Error(
			"用法：node scripts/jianku.mjs setup|frontend|check|build|release|sign|dmg|config [darwin|win32|linux]",
		);
	}
	if (command === "config") {
		console.log(
			JSON.stringify(
				jiankuBuildConfiguration(process.argv[3] ?? process.platform),
				null,
				2,
			),
		);
		return;
	}
	prepareEnvironment();
	if (command === "sign") {
		signMacBundle();
	} else if (command === "dmg") {
		packageMacDmg(
			process.argv[3] === "debug" ? "debug" : "release",
			explicitTarget,
		);
	} else if (command === "setup") {
		const isWinArm64 =
			process.platform === "win32" &&
			(process.arch === "arm64" || explicitTarget?.startsWith("aarch64"));
		run("bun", [
			"install",
			"--frozen-lockfile",
			...(isWinArm64 ? ["--ignore-scripts"] : []),
		]);
		run("node", ["scripts/setup.js"]);
		if (process.platform === "darwin") {
			run("node", ["scripts/build-android-capture.mjs"]);
		}
	} else if (command === "frontend") {
		run("bun", ["run", "build"], desktop);
	} else {
		checkNativeTools();
		const { config, bundle } = jiankuBuildConfiguration();
		if (command === "check") {
			environment.TAURI_CONFIG = JSON.stringify(config);
			run("cargo", ["fmt", "--all", "--check"]);
			run("cargo", [
				"check",
				"--locked",
				"-p",
				"cap-desktop",
				...(explicitTarget ? ["--target", explicitTarget] : []),
			]);
		} else {
			buildSidecars();
			const configDir = path.join(root, "target");
			mkdirSync(configDir, { recursive: true });
			const configPath = path.join(configDir, "jianku-tauri-config.json");
			writeFileSync(configPath, JSON.stringify(config, null, 2));
			run(
				"bun",
				[
					"run",
					"tauri",
					"build",
					...(profile === "debug" ? ["--debug"] : []),
					...(explicitTarget ? ["--target", explicitTarget] : []),
					"--bundles",
					bundle,
					"--config",
					configPath,
				],
				desktop,
			);
			if (
				process.platform === "darwin" &&
				(!explicitTarget || explicitTarget.endsWith("apple-darwin"))
			) {
				signMacBundle();
			}
		}
	}
}

try {
	main();
} catch (error) {
	console.error(error instanceof Error ? error.message : String(error));
	process.exitCode = 1;
}
