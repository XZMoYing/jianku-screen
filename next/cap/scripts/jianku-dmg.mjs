import { spawnSync } from "node:child_process";
import {
	copyFileSync,
	existsSync,
	mkdirSync,
	mkdtempSync,
	readFileSync,
	rmSync,
	statSync,
	symlinkSync,
	unlinkSync,
} from "node:fs";
import { homedir, tmpdir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const desktop = path.join(root, "apps/desktop");

function run(command, args, opts = {}) {
	const result = spawnSync(command, args, {
		cwd: root,
		stdio: opts.capture ? "pipe" : "inherit",
		encoding: "utf8",
		timeout: opts.timeout ?? 300_000,
	});
	if (result.error) throw result.error;
	if (!opts.allowFail && result.status !== 0) {
		if (opts.capture) {
			console.error(result.stdout);
			console.error(result.stderr);
		}
		throw new Error(
			`${command} ${args.join(" ")} exited with ${result.status}`,
		);
	}
	return result;
}

function findSigningIdentity() {
	if (process.env.APPLE_SIGNING_IDENTITY) {
		return {
			identity: process.env.APPLE_SIGNING_IDENTITY,
			keychain: process.env.JIANKU_SIGNING_KEYCHAIN,
		};
	}
	const loginKeychain = path.join(
		homedir(),
		"Library/Keychains/login.keychain-db",
	);
	if (existsSync(loginKeychain)) {
		const res = spawnSync(
			"security",
			["find-identity", "-p", "codesigning", loginKeychain],
			{ encoding: "utf8" },
		);
		const match =
			res.status === 0
				? res.stdout.match(/([0-9A-F]{40})\s+"JiankuLocalSign"/)
				: null;
		if (match) {
			return { identity: match[1], keychain: loginKeychain };
		}
	}
	return { identity: "-", keychain: undefined };
}

export function packageMacDmg(profile = "release", targetTriple = null) {
	if (process.platform !== "darwin") {
		throw new Error("DMG packaging is only supported on macOS");
	}
	const conf = JSON.parse(
		readFileSync(
			path.join(desktop, "src-tauri/tauri.jianku.conf.json"),
			"utf8",
		),
	);
	const version = conf.version ?? "0.2.0";
	const arch = targetTriple
		? targetTriple.startsWith("aarch64")
			? "arm64"
			: "x64"
		: process.arch === "arm64"
			? "arm64"
			: "x64";
	const appName = "Jianku Screen Next.app";
	const baseTargetDir = targetTriple
		? path.join(root, "target", targetTriple, profile)
		: path.join(root, "target", profile);
	const appPath = path.join(baseTargetDir, "bundle/macos", appName);
	if (!existsSync(appPath)) {
		throw new Error(`Signed app bundle not found: ${appPath}`);
	}

	run("codesign", ["--verify", "--deep", "--strict", appPath]);

	const bgPath = path.join(
		desktop,
		"src-tauri/assets/jianku-dmg-background.png",
	);
	const dmgDir = path.join(baseTargetDir, "bundle/dmg");
	mkdirSync(dmgDir, { recursive: true });
	const finalDmg = path.join(
		dmgDir,
		`Jianku-Screen-Next-${version}-${arch}.dmg`,
	);
	if (existsSync(finalDmg)) unlinkSync(finalDmg);

	const workDir = mkdtempSync(path.join(tmpdir(), "jianku-dmg-"));
	const stageDir = path.join(workDir, "stage");
	const rwDmg = path.join(workDir, "staging.dmg");
	const volumeName = "简库镜传 Next";
	let mountedDevice = null;

	try {
		mkdirSync(stageDir, { recursive: true });
		run("ditto", [appPath, path.join(stageDir, appName)]);
		symlinkSync("/Applications", path.join(stageDir, "Applications"));

		const bgDir = path.join(stageDir, ".background");
		mkdirSync(bgDir, { recursive: true });
		const hasBg = existsSync(bgPath);
		if (hasBg) {
			copyFileSync(bgPath, path.join(bgDir, "jianku-dmg-background.png"));
		}

		run("hdiutil", [
			"create",
			"-volname",
			volumeName,
			"-srcfolder",
			stageDir,
			"-ov",
			"-fs",
			"HFS+",
			"-format",
			"UDRW",
			rwDmg,
		]);

		const attach = run(
			"hdiutil",
			["attach", "-readwrite", "-noverify", "-noautoopen", rwDmg],
			{ capture: true },
		);
		const devMatch = attach.stdout.match(/^(\/dev\/disk\d+)/m);
		mountedDevice = devMatch?.[1] ?? null;
		const mountMatch = attach.stdout.match(/(\/Volumes\/[^\r\n]+)/);
		const mountPoint = mountMatch?.[1]?.trim() ?? `/Volumes/${volumeName}`;

		if (hasBg && existsSync(mountPoint)) {
			const appleScript = `
tell application "Finder"
	tell disk "${volumeName}"
		open
		set current view of container window to icon view
		set toolbar visible of container window to false
		set statusbar visible of container window to false
		set bounds of container window to {180, 120, 840, 520}
		set theViewOptions to the icon view options of container window
		set arrangement of theViewOptions to not arranged
		set icon size of theViewOptions to 112
		set text size of theViewOptions to 13
		set background picture of theViewOptions to file ".background:jianku-dmg-background.png"
		set position of item "${appName}" of container window to {180, 185}
		set position of item "Applications" of container window to {480, 185}
		update without registering applications
		delay 1
		close
	end tell
end tell
`;
			const styled = run("osascript", ["-e", appleScript], {
				allowFail: true,
				capture: true,
				timeout: 30_000,
			});
			if (styled.status !== 0) {
				console.warn(
					"Finder layout scripting skipped (non-fatal):",
					styled.stderr?.trim() || "unknown error",
				);
			}
		}

		run("sync", []);
		if (mountedDevice) {
			run("hdiutil", ["detach", mountedDevice, "-quiet"]);
			mountedDevice = null;
		}

		run("hdiutil", [
			"convert",
			rwDmg,
			"-format",
			"UDZO",
			"-imagekey",
			"zlib-level=9",
			"-o",
			finalDmg,
		]);

		const { identity, keychain } = findSigningIdentity();
		run("codesign", [
			"--force",
			"--sign",
			identity,
			...(keychain ? ["--keychain", keychain] : []),
			finalDmg,
		]);
		run("codesign", ["--verify", "--verbose=2", finalDmg]);
		run("hdiutil", ["verify", finalDmg]);

		const mb = (statSync(finalDmg).size / 1048576).toFixed(2);
		console.log(`DMG READY: ${finalDmg} (${mb} MB)`);
		return finalDmg;
	} finally {
		if (mountedDevice) {
			run("hdiutil", ["detach", mountedDevice, "-force"], { allowFail: true });
		}
		rmSync(workDir, { recursive: true, force: true });
	}
}

if (
	process.argv[1] &&
	path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)
) {
	packageMacDmg(process.argv[2] === "debug" ? "debug" : "release");
}
