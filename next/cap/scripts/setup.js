// @ts-check

import { exec as execCb, execFile as execFileCb } from "node:child_process";
import { createHash } from "node:crypto";
import * as fs from "node:fs/promises";
import * as path from "node:path";
import { env } from "node:process";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";
import { createLinuxBundleConfig } from "./linux-bundle-config.mjs";

const exec = promisify(execCb);
const execFile = promisify(execFileCb);

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

const __root = path.resolve(path.join(__dirname, ".."));
const targetDir = path.join(__root, "target");

const arch =
	process.env.RUST_TARGET_TRIPLE?.split("-")[0] ??
	(process.arch === "arm64" ? "aarch64" : "x86_64");

const FFMPEG_CARGO_ENV = `[env]
FFMPEG_DIR = { relative = true, force = true, value = "target/native-deps" }
`;

function cargoConfigPath(value) {
	return value.replaceAll("\\", "/");
}

async function main() {
	await fs.mkdir(targetDir, { recursive: true });

	let cargoConfigContents = "";
	let cargoBuildContents = "";
	const sccachePath = await findExecutable("sccache");
	const useSccache = env.CAP_USE_SCCACHE === "1";

	if (sccachePath && useSccache && (await canUseSccache(sccachePath))) {
		cargoBuildContents += `\n[build]\nrustc-wrapper = "${sccachePath.replaceAll("\\", "/")}"\n`;
		console.log(`Using sccache at ${sccachePath}`);
	} else if (!sccachePath)
		console.log("sccache not found, using rustc directly");
	else if (!useSccache)
		console.log(
			`sccache found at ${sccachePath}, using rustc directly. Set CAP_USE_SCCACHE=1 to enable it.`,
		);

	if (process.platform === "darwin") {
		cargoConfigContents += FFMPEG_CARGO_ENV;

		const NATIVE_DEPS_VERSION = "v0.25";
		const NATIVE_DEPS_URL = `https://github.com/spacedriveapp/native-deps/releases/download/${NATIVE_DEPS_VERSION}`;

		const NATIVE_DEPS_ASSETS = {
			x86_64: "native-deps-x86_64-darwin-apple.tar.xz",
			aarch64: "native-deps-aarch64-darwin-apple.tar.xz",
		};

		const nativeDepsTar = NATIVE_DEPS_ASSETS[arch];
		const nativeDepsTarPath = path.join(
			targetDir,
			`${NATIVE_DEPS_VERSION}-${nativeDepsTar}`,
		);
		let downloadedNativeDeps = false;

		if (!(await fileExists(nativeDepsTarPath))) {
			console.log(`Downloading ${nativeDepsTar}`);
			const nativeDepsBytes = await fetch(`${NATIVE_DEPS_URL}/${nativeDepsTar}`)
				.then((r) => r.blob())
				.then((b) => b.arrayBuffer());
			await fs.writeFile(nativeDepsTarPath, Buffer.from(nativeDepsBytes));
			console.log("Downloaded native deps");
			downloadedNativeDeps = true;
		} else console.log(`Using cached ${nativeDepsTar}`);

		const nativeDepsFolder = `native-deps`;
		const nativeDepsDir = path.join(targetDir, nativeDepsFolder);
		const frameworkDir = path.join(nativeDepsDir, "Spacedrive.framework");
		if (downloadedNativeDeps || !(await fileExists(nativeDepsDir))) {
			await fs.mkdir(nativeDepsDir, { recursive: true });
			await execFile("tar", ["xf", nativeDepsTarPath, "-C", nativeDepsDir]);
			console.log(`Extracted ${nativeDepsFolder}`);
		} else console.log(`Using cached ${nativeDepsFolder}`);

		const frameworkTargetDir = path.join(
			targetDir,
			"Frameworks",
			"Spacedrive.framework",
		);
		const debugDir = path.join(targetDir, "debug");
		const nativeLibDir = path.join(nativeDepsDir, "lib");
		const needsFrameworkSync =
			downloadedNativeDeps ||
			!(await fileExists(frameworkTargetDir)) ||
			(await missingFiles(debugDir, await fs.readdir(nativeLibDir)).then(
				(files) => files.length > 0,
			));

		if (needsFrameworkSync) {
			await trimMacOSFramework(frameworkDir);
			console.log("Trimmed .framework");

			console.log("Signing .framework libraries");
			await signMacOSFrameworkLibs(frameworkDir);
			console.log("Signed .framework libraries");

			await fs.rm(frameworkTargetDir, { recursive: true }).catch(() => {});
			await fs.cp(
				frameworkDir,
				path.join(targetDir, "Frameworks", "Spacedrive.framework"),
				{ recursive: true },
			);

			await fs.mkdir(debugDir, { recursive: true });
			const nativeLibs = await fs.readdir(nativeLibDir);
			for (const name of nativeLibs) {
				await fs.copyFile(
					path.join(nativeLibDir, name),
					path.join(debugDir, name),
				);
			}
			console.log("Copied ffmpeg dylibs to target/debug");
		} else console.log("Using cached macOS native deps setup");

		const onnxRuntimePath = await setupMacOSOnnxRuntime();
		cargoConfigContents += `ORT_DYLIB_PATH = { relative = true, force = true, value = "${path.relative(
			__root,
			onnxRuntimePath,
		)}" }\n`;
	} else if (process.platform === "win32") {
		cargoConfigContents += FFMPEG_CARGO_ENV;

		const vcComponent =
			arch === "aarch64"
				? "Microsoft.VisualStudio.Component.VC.Tools.ARM64"
				: "Microsoft.VisualStudio.Component.VC.Tools.x86.x64";
		await ensureMsvcVersion(vcComponent);

		const FFMPEG_ASSETS = {
			x86_64: {
				version: "7.1",
				name: "ffmpeg-7.1-full_build-shared",
				zip: "ffmpeg-7.1.zip",
				url: "https://github.com/GyanD/codexffmpeg/releases/download/7.1/ffmpeg-7.1-full_build-shared.zip",
			},
			aarch64: {
				version: "7.1.5",
				name: "ffmpeg-n7.1.5-12-g1fdbca85aa-winarm64-gpl-shared-7.1",
				zip: "ffmpeg-7.1.5-winarm64-gpl-shared.zip",
				url: "https://github.com/BtbN/FFmpeg-Builds/releases/download/autobuild-2026-07-31-14-10/ffmpeg-n7.1.5-12-g1fdbca85aa-winarm64-gpl-shared-7.1.zip",
				sha256:
					"717ed0a06dcdf1b4aee835615d8dcd968b268f89035bf1aba75d055661d29b9f",
			},
		};
		const ffmpegAsset = FFMPEG_ASSETS[arch];
		if (!ffmpegAsset)
			throw new Error(`Unsupported Windows arch for FFmpeg: ${arch}`);

		await fs.mkdir(targetDir, { recursive: true });

		let downloadedFfmpeg = false;
		const ffmpegZip = ffmpegAsset.zip;
		const ffmpegZipPath = path.join(targetDir, ffmpegZip);
		if (ffmpegAsset.sha256) {
			const existed = await fileExists(ffmpegZipPath);
			await downloadVerifiedAsset({
				name: ffmpegZip,
				url: ffmpegAsset.url,
				sha256: ffmpegAsset.sha256,
			});
			downloadedFfmpeg = !existed;
		} else if (!(await fileExists(ffmpegZipPath))) {
			const res = await fetch(ffmpegAsset.url);
			if (!res.ok) {
				throw new Error(
					`Failed to download ${ffmpegZip} (${ffmpegAsset.url}): HTTP ${res.status}`,
				);
			}
			const ffmpegZipBytes = await res.arrayBuffer();
			await fs.writeFile(ffmpegZipPath, Buffer.from(ffmpegZipBytes));
			console.log(
				`Downloaded ${ffmpegZip} (${ffmpegZipBytes.byteLength} bytes)`,
			);
			downloadedFfmpeg = true;
		} else console.log(`Using cached ${ffmpegZip}`);

		const ffmpegDir = path.join(targetDir, "ffmpeg");
		const ffmpegMarkerPath = path.join(ffmpegDir, ".asset.txt");
		const currentFfmpegMarker = await fs
			.readFile(ffmpegMarkerPath, "utf-8")
			.then((value) => value.trim())
			.catch(() => null);
		if (
			!(await fileExists(ffmpegDir)) ||
			downloadedFfmpeg ||
			currentFfmpegMarker !== ffmpegAsset.name
		) {
			const extractTmp = path.join(targetDir, "ffmpeg-extract-tmp");
			await fs
				.rm(extractTmp, { recursive: true, force: true })
				.catch(() => {});
			const zipStat = await fs.stat(ffmpegZipPath);
			console.log(`Extracting ${ffmpegZip} (${zipStat.size} bytes)`);
			await extractWindowsZip(ffmpegZipPath, extractTmp);
			const entries = await fs.readdir(extractTmp);
			let sourceDir = null;
			if (
				(await fileExists(path.join(extractTmp, "bin"))) &&
				(await fileExists(path.join(extractTmp, "lib")))
			) {
				sourceDir = extractTmp;
			} else {
				for (const entry of entries) {
					const candidate = path.join(extractTmp, entry);
					if (
						(await fileExists(path.join(candidate, "bin"))) &&
						(await fileExists(path.join(candidate, "lib")))
					) {
						sourceDir = candidate;
						break;
					}
				}
			}
			if (!sourceDir) {
				throw new Error(
					`Extracted ${ffmpegZip} did not contain bin/ and lib/. Found entries: ${entries.join(", ")}`,
				);
			}
			await fs.rm(ffmpegDir, { recursive: true, force: true }).catch(() => {});
			await fs.rename(sourceDir, ffmpegDir);
			await fs
				.rm(extractTmp, { recursive: true, force: true })
				.catch(() => {});
			await fs.writeFile(ffmpegMarkerPath, ffmpegAsset.name);
			console.log("Extracted ffmpeg");
		} else console.log("Using cached ffmpeg");

		const ffmpegProfileDirs = windowsProfileDirs();
		for (const profileDir of ffmpegProfileDirs) {
			await fs.mkdir(profileDir, { recursive: true });
			for (const name of await fs.readdir(path.join(ffmpegDir, "bin"))) {
				await fs.copyFile(
					path.join(ffmpegDir, "bin", name),
					path.join(profileDir, name),
				);
			}
		}
		console.log("Copied ffmpeg DLLs to target profile directories");

		if (!(await fileExists(path.join(targetDir, "native-deps"))))
			await fs.mkdir(path.join(targetDir, "native-deps"), { recursive: true });

		await fs.cp(
			path.join(ffmpegDir, "lib"),
			path.join(targetDir, "native-deps", "lib"),
			{
				recursive: true,
				force: true,
			},
		);
		await fs.cp(
			path.join(ffmpegDir, "include"),
			path.join(targetDir, "native-deps", "include"),
			{
				recursive: true,
				force: true,
			},
		);
		console.log("Copied ffmpeg/lib and ffmpeg/include to target/native-deps");

		await setupWindowsDxc();

		const onnxRuntimePath = await setupWindowsOnnxRuntime();
		cargoConfigContents += `ORT_DYLIB_PATH = { relative = true, force = true, value = "${cargoConfigPath(
			path.relative(__root, onnxRuntimePath),
		)}" }\n`;

		const vswherePath = path.join(
			process.env["ProgramFiles(x86)"] || "C:\\Program Files (x86)",
			"Microsoft Visual Studio",
			"Installer",
			"vswhere.exe",
		);
		const { stdout: vcInstallDir } = await execFile(vswherePath, [
			"-latest",
			"-products",
			"*",
			"-requires",
			vcComponent,
			"-property",
			"installationPath",
		]);
		if (!vcInstallDir.trim())
			throw new Error(
				"Visual Studio C++ build tools installation was not found",
			);

		const llvmDirs = arch === "aarch64" ? ["ARM64", "x64"] : ["x64", "ARM64"];
		let libclangPath = null;
		const envLibclang = process.env.LIBCLANG_PATH?.trim();
		if (envLibclang) {
			const envCandidates = [
				envLibclang,
				path.join(envLibclang, "libclang.dll"),
			];
			for (const candidate of envCandidates) {
				if (
					(await fileExists(candidate)) &&
					candidate.toLowerCase().endsWith(".dll")
				) {
					libclangPath = candidate;
					break;
				}
			}
		}
		if (!libclangPath) {
			for (const llvmDir of llvmDirs) {
				const candidate = path.join(
					vcInstallDir.trim(),
					`VC/Tools/LLVM/${llvmDir}/bin/libclang.dll`,
				);
				if (await fileExists(candidate)) {
					libclangPath = candidate;
					break;
				}
			}
		}
		if (!libclangPath) {
			const fallbacks = [
				path.join(
					process.env.ProgramFiles || "C:\\Program Files",
					"LLVM/bin/libclang.dll",
				),
				path.join(
					process.env["ProgramFiles(x86)"] || "C:\\Program Files (x86)",
					"LLVM/bin/libclang.dll",
				),
			];
			for (const candidate of fallbacks) {
				if (await fileExists(candidate)) {
					libclangPath = candidate;
					break;
				}
			}
		}
		if (!libclangPath)
			throw new Error(
				`Visual Studio LLVM libclang was not found under ${path.join(
					vcInstallDir.trim(),
					"VC/Tools/LLVM",
				)}`,
			);

		console.log(`Using libclang at ${libclangPath}`);
		const clangExe = path.join(path.dirname(libclangPath), "clang.exe");
		if (await fileExists(clangExe)) {
			try {
				const { stdout: clangVer } = await execFile(clangExe, ["--version"]);
				console.log(`clang: ${clangVer.split(/\r?\n/)[0]}`);
			} catch {
				// best-effort version diagnostic only
			}
		}

		cargoConfigContents += `LIBCLANG_PATH = "${libclangPath.replaceAll(
			"\\",
			"/",
		)}"\n`;

		const cmakePath = path.join(
			vcInstallDir.trim(),
			"Common7/IDE/CommonExtensions/Microsoft/CMake/CMake/bin/cmake.exe",
		);
		if (await fileExists(cmakePath))
			cargoConfigContents += `CMAKE = "${cargoConfigPath(cmakePath)}"\n`;
		else if (!(await findExecutable("cmake")))
			throw new Error(
				"CMake was not found. Install the Visual Studio C++ CMake tools component.",
			);
	} else if (process.platform === "linux") {
		const triple = process.env.RUST_TARGET_TRIPLE;
		if (triple) {
			cargoConfigContents += FFMPEG_CARGO_ENV;

			const NATIVE_DEPS_VERSION = "v0.26";
			const NATIVE_DEPS_URL = `https://github.com/spacedriveapp/native-deps/releases/download/${NATIVE_DEPS_VERSION}`;
			const NATIVE_DEPS_ASSETS = {
				x86_64: "native-deps-x86_64-linux-gnu.tar.xz",
				aarch64: "native-deps-aarch64-linux-gnu.tar.xz",
			};

			const nativeDepsTar = NATIVE_DEPS_ASSETS[arch];
			if (!nativeDepsTar)
				throw new Error(`Unsupported Linux arch for native deps: ${arch}`);

			const nativeDepsTarPath = path.join(
				targetDir,
				`${NATIVE_DEPS_VERSION}-${nativeDepsTar}`,
			);
			let downloadedNativeDeps = false;
			if (!(await fileExists(nativeDepsTarPath))) {
				console.log(`Downloading ${nativeDepsTar}`);
				const bytes = await fetch(`${NATIVE_DEPS_URL}/${nativeDepsTar}`)
					.then((r) => r.blob())
					.then((b) => b.arrayBuffer());
				await fs.writeFile(nativeDepsTarPath, Buffer.from(bytes));
				console.log("Downloaded native deps");
				downloadedNativeDeps = true;
			} else console.log(`Using cached ${nativeDepsTar}`);

			const nativeDepsDir = path.join(targetDir, "native-deps");
			const nativeLibDir = path.join(nativeDepsDir, "lib");
			if (downloadedNativeDeps || !(await fileExists(nativeLibDir))) {
				await fs
					.rm(nativeDepsDir, { recursive: true, force: true })
					.catch(() => {});
				await fs.mkdir(nativeDepsDir, { recursive: true });
				await execFile("tar", ["xf", nativeDepsTarPath, "-C", nativeDepsDir]);
				console.log("Extracted native-deps");
			} else console.log("Using cached native-deps");

			const onnxRuntimePath = await setupLinuxOnnxRuntime();
			const debLibDir = path.join(nativeDepsDir, "cap-deb-libs");
			await fs.rm(debLibDir, { recursive: true, force: true }).catch(() => {});
			await fs.mkdir(debLibDir, { recursive: true });

			const profileDirs = [];
			for (const profile of ["debug", "release"]) {
				profileDirs.push(path.join(targetDir, profile));
				profileDirs.push(path.join(targetDir, triple, profile));
			}
			for (const dir of profileDirs) await fs.mkdir(dir, { recursive: true });

			const sonameLibs = (await fs.readdir(nativeLibDir)).filter((name) =>
				/\.so\.\d+$/.test(name),
			);
			for (const name of sonameLibs) {
				const realPath = await fs.realpath(path.join(nativeLibDir, name));
				await fs.copyFile(realPath, path.join(debLibDir, name));
				for (const dir of profileDirs)
					await fs.copyFile(realPath, path.join(dir, name));
			}
			const onnxRuntimeName = path.basename(onnxRuntimePath);
			const onnxRuntimeNames = [onnxRuntimeName, `${onnxRuntimeName}.1`];
			for (const name of onnxRuntimeNames) {
				await fs.copyFile(onnxRuntimePath, path.join(debLibDir, name));
				for (const dir of profileDirs)
					await fs.copyFile(onnxRuntimePath, path.join(dir, name));
			}
			const bundledLibraries = [
				...new Set([...sonameLibs, ...onnxRuntimeNames]),
			];
			console.log(
				`Staged ${bundledLibraries.length} shared libraries for Linux bundling`,
			);
			await writeLinuxTauriConfig(bundledLibraries);

			cargoConfigContents += `ORT_DYLIB_PATH = { relative = true, force = true, value = "${cargoConfigPath(
				path.relative(__root, onnxRuntimePath),
			)}" }\n`;
			cargoConfigContents += `\n[target.${triple}]\nrustflags = ["-C", "link-arg=-Wl,-rpath,$ORIGIN", "-C", "link-arg=-Wl,-rpath,$ORIGIN/../lib/cap"]\n`;
		} else {
			const onnxRuntimePath = await setupLinuxOnnxRuntime();
			cargoConfigContents += `[env]\nORT_DYLIB_PATH = { relative = true, force = true, value = "${cargoConfigPath(
				path.relative(__root, onnxRuntimePath),
			)}" }\n`;
		}
	}

	await fs.mkdir(path.join(__root, ".cargo"), { recursive: true });
	await writeFileIfChanged(
		path.join(__root, ".cargo/config.toml"),
		cargoConfigContents + cargoBuildContents,
	);
}

main();

async function trimMacOSFramework(frameworkDir) {
	const headersDir = path.join(frameworkDir, "Headers");
	const librariesDir = path.join(frameworkDir, "Libraries");

	const libraries = await fs.readdir(librariesDir);

	const unnecessaryLibraries = libraries.filter(
		(v) =>
			!(
				v.startsWith("libav") ||
				v.startsWith("libsw") ||
				v.startsWith("libpostproc")
			),
	);

	for (const lib of unnecessaryLibraries) {
		await fs.rm(path.join(librariesDir, lib), { recursive: true });
	}

	const headers = await fs.readdir(headersDir);

	const unnecessaryHeaders = headers.filter(
		(v) =>
			!(
				v.startsWith("libav") ||
				v.startsWith("libsw") ||
				v.startsWith("libpostproc")
			),
	);

	for (const header of unnecessaryHeaders) {
		await fs.rm(path.join(headersDir, header), { recursive: true });
	}

	const modelsPath = path.join(frameworkDir, "Resources", "Models");
	if (await fileExists(modelsPath))
		await fs.rm(modelsPath, {
			recursive: true,
		});
}

async function signMacOSFrameworkLibs(frameworkDir) {
	const signId = env.APPLE_SIGNING_IDENTITY || "-";
	const keychain = env.APPLE_KEYCHAIN ? `--keychain ${env.APPLE_KEYCHAIN}` : "";
	const timestamp = signId === "-" ? "" : "--timestamp";

	// Sign dylibs (Required for them to work on macOS 13+)
	await fs
		.readdir(path.join(frameworkDir, "Libraries"), {
			recursive: true,
			withFileTypes: true,
		})
		.then((files) =>
			Promise.all(
				files
					.filter((entry) => entry.isFile() && entry.name.endsWith(".dylib"))
					.map((entry) =>
						exec(
							`codesign ${keychain} ${timestamp} -s "${signId}" -f "${path.join(
								entry.parentPath,
								entry.name,
							)}"`,
						),
					),
			),
		);
}

async function setupMacOSOnnxRuntime() {
	const asset =
		arch === "aarch64"
			? {
					version: "1.24.2",
					name: "onnxruntime-osx-arm64-1.24.2.tgz",
				}
			: {
					version: "1.23.2",
					name: "onnxruntime-osx-x86_64-1.23.2.tgz",
				};
	const url = `https://github.com/microsoft/onnxruntime/releases/download/v${asset.version}/${asset.name}`;
	const archivePath = path.join(targetDir, asset.name);
	const extractDir = path.join(targetDir, asset.name.replace(/\.tgz$/, ""));
	const outputDir = path.join(targetDir, "native-deps", "onnxruntime", "lib");
	const outputPath = path.join(outputDir, "libonnxruntime.dylib");
	const markerPath = path.join(outputDir, "asset.txt");
	const marker = await fs
		.readFile(markerPath, "utf-8")
		.then((value) => value.trim())
		.catch(() => null);

	if (!(await fileExists(archivePath))) {
		console.log(`Downloading ${asset.name}`);
		const bytes = await fetch(url)
			.then((r) => r.blob())
			.then((b) => b.arrayBuffer());
		await fs.writeFile(archivePath, Buffer.from(bytes));
		console.log(`Downloaded ${asset.name}`);
	} else console.log(`Using cached ${asset.name}`);

	if (!(await fileExists(outputPath)) || marker !== asset.name) {
		await fs.rm(extractDir, { recursive: true, force: true }).catch(() => {});
		await execFile("tar", ["xf", archivePath, "-C", targetDir]);
		await fs.mkdir(outputDir, { recursive: true });
		await fs.copyFile(
			path.join(extractDir, "lib", "libonnxruntime.dylib"),
			outputPath,
		);
		await signMacOSDylib(outputPath);
		await fs.writeFile(markerPath, asset.name);
		console.log("Prepared ONNX Runtime dylib");
	} else {
		console.log("Using cached ONNX Runtime dylib");
		if (env.APPLE_SIGNING_IDENTITY) await signMacOSDylib(outputPath);
	}

	return outputPath;
}

async function setupWindowsOnnxRuntime() {
	const assets = {
		x86_64: {
			version: "1.24.2",
			name: "onnxruntime-win-x64-1.24.2.zip",
		},
		aarch64: {
			version: "1.24.2",
			name: "onnxruntime-win-arm64-1.24.2.zip",
		},
	};
	const asset = assets[arch];
	if (!asset)
		throw new Error(`Unsupported Windows arch for ONNX Runtime: ${arch}`);

	const url = `https://github.com/microsoft/onnxruntime/releases/download/v${asset.version}/${asset.name}`;
	const archivePath = path.join(targetDir, asset.name);
	const extractDir = path.join(targetDir, asset.name.replace(/\.zip$/, ""));
	const outputDir = path.join(targetDir, "native-deps", "onnxruntime", "lib");
	const outputPath = path.join(outputDir, "onnxruntime.dll");
	const markerPath = path.join(outputDir, "asset.txt");
	const marker = await fs
		.readFile(markerPath, "utf-8")
		.then((value) => value.trim())
		.catch(() => null);

	if (!(await fileExists(archivePath))) {
		console.log(`Downloading ${asset.name}`);
		const res = await fetch(url);
		if (!res.ok)
			throw new Error(`Failed to download ${asset.name}: HTTP ${res.status}`);
		const bytes = await res.arrayBuffer();
		await fs.writeFile(archivePath, Buffer.from(bytes));
		console.log(`Downloaded ${asset.name} (${bytes.byteLength} bytes)`);
	} else console.log(`Using cached ${asset.name}`);

	if (!(await fileExists(outputPath)) || marker !== asset.name) {
		const ortTmp = path.join(targetDir, "ort-extract-tmp");
		await fs.rm(ortTmp, { recursive: true, force: true }).catch(() => {});
		await extractWindowsZip(archivePath, ortTmp);
		let libDir = path.join(ortTmp, "lib");
		if (!(await fileExists(path.join(libDir, "onnxruntime.dll")))) {
			const subEntries = await fs.readdir(ortTmp);
			for (const entry of subEntries) {
				const candidate = path.join(ortTmp, entry, "lib");
				if (await fileExists(path.join(candidate, "onnxruntime.dll"))) {
					libDir = candidate;
					break;
				}
			}
		}
		if (!(await fileExists(path.join(libDir, "onnxruntime.dll"))))
			throw new Error(`ONNX Runtime archive is missing onnxruntime.dll`);
		await fs.rm(outputDir, { recursive: true, force: true }).catch(() => {});
		await fs.mkdir(outputDir, { recursive: true });
		const dllNames = (await fs.readdir(libDir)).filter((name) =>
			name.toLowerCase().endsWith(".dll"),
		);

		for (const name of dllNames) {
			await fs.copyFile(path.join(libDir, name), path.join(outputDir, name));
		}
		await fs.rm(ortTmp, { recursive: true, force: true }).catch(() => {});
		await fs.writeFile(markerPath, asset.name);
		console.log("Prepared ONNX Runtime DLLs");
	} else console.log("Using cached ONNX Runtime DLLs");

	const dllNames = (await fs.readdir(outputDir)).filter((name) =>
		name.toLowerCase().endsWith(".dll"),
	);
	for (const profileDir of windowsProfileDirs()) {
		await fs.mkdir(profileDir, { recursive: true });
		for (const name of dllNames) {
			await fs.copyFile(
				path.join(outputDir, name),
				path.join(profileDir, name),
			);
		}
	}
	console.log("Copied ONNX Runtime DLLs to target profile directories");

	return outputPath;
}

function windowsProfileDirs() {
	const profileDirs = [
		path.join(targetDir, "debug"),
		path.join(targetDir, "release"),
	];
	if (process.env.RUST_TARGET_TRIPLE)
		for (const profile of ["debug", "release"])
			profileDirs.push(
				path.join(targetDir, process.env.RUST_TARGET_TRIPLE, profile),
			);
	return profileDirs;
}

async function setupLinuxOnnxRuntime() {
	const version = "1.24.3";
	const platformArch = { x86_64: "x64", aarch64: "aarch64" }[arch];
	if (!platformArch)
		throw new Error(`Unsupported Linux arch for ONNX Runtime: ${arch}`);

	const archiveName = `onnxruntime-linux-${platformArch}-${version}.tgz`;
	const archivePath = path.join(targetDir, archiveName);
	const extractDir = path.join(targetDir, archiveName.replace(/\.tgz$/, ""));
	const outputDir = path.join(targetDir, "native-deps", "onnxruntime", "lib");
	const outputPath = path.join(outputDir, "libonnxruntime.so");
	const markerPath = path.join(outputDir, "asset.txt");
	const marker = await fs
		.readFile(markerPath, "utf-8")
		.then((value) => value.trim())
		.catch(() => null);

	if (!(await fileExists(archivePath))) {
		const response = await fetch(
			`https://github.com/microsoft/onnxruntime/releases/download/v${version}/${archiveName}`,
		);
		if (!response.ok)
			throw new Error(
				`Failed to download ${archiveName}: HTTP ${response.status}`,
			);
		await fs.writeFile(archivePath, Buffer.from(await response.arrayBuffer()));
		console.log(`Downloaded ${archiveName}`);
	} else console.log(`Using cached ${archiveName}`);

	if (!(await fileExists(outputPath)) || marker !== archiveName) {
		await fs.rm(extractDir, { recursive: true, force: true }).catch(() => {});
		await execFile("tar", ["xf", archivePath, "-C", targetDir]);
		await fs.mkdir(outputDir, { recursive: true });
		await fs.copyFile(
			path.join(extractDir, "lib", "libonnxruntime.so"),
			outputPath,
		);
		await fs.writeFile(markerPath, archiveName);
		console.log("Prepared ONNX Runtime shared library");
	} else console.log("Using cached ONNX Runtime shared library");

	return outputPath;
}

async function setupWindowsDxc() {
	const asset = {
		version: "1.9.2607.13",
		name: "microsoft.direct3d.dxc.1.9.2607.13.zip",
		url: "https://api.nuget.org/v3-flatcontainer/microsoft.direct3d.dxc/1.9.2607.13/microsoft.direct3d.dxc.1.9.2607.13.nupkg",
		sha256: "5d6acd23089b2979a3c1d39b7e31227da989a47b5d9f3db57111ad4717ea537e",
	};
	const assetArch = { x86_64: "x64", aarch64: "arm64" }[arch];
	if (!assetArch)
		throw new Error(`Unsupported Windows architecture for DXC: ${arch}`);

	const archivePath = await downloadVerifiedAsset(asset);
	const extractDir = path.join(targetDir, asset.name.replace(/\.zip$/, ""));
	const outputDir = path.join(targetDir, "native-deps", "dxc");
	const markerPath = path.join(outputDir, "asset.txt");
	const marker = `${asset.name}:${assetArch}:${asset.sha256}`;
	const currentMarker = await fs
		.readFile(markerPath, "utf-8")
		.then((value) => value.trim())
		.catch(() => null);
	const files = [
		{
			name: "dxcompiler.dll",
			source: ["build", "native", "bin", assetArch, "dxcompiler.dll"],
			runtime: true,
		},
		{
			name: "dxil.dll",
			source: ["build", "native", "bin", assetArch, "dxil.dll"],
			runtime: true,
		},
		{ name: "LICENSE-LLVM.txt", source: ["LICENSE-LLVM.txt"] },
		{ name: "LICENSE-MS.txt", source: ["LICENSE-MS.txt"] },
	];
	const missingAssets = await missingFiles(
		outputDir,
		files.map((file) => file.name),
	);

	if (currentMarker !== marker || missingAssets.length > 0) {
		await fs.rm(extractDir, { recursive: true, force: true }).catch(() => {});
		await extractWindowsZip(archivePath, extractDir);
		await fs.rm(outputDir, { recursive: true, force: true }).catch(() => {});
		await fs.mkdir(outputDir, { recursive: true });
		for (const file of files)
			await fs.copyFile(
				path.join(extractDir, ...file.source),
				path.join(outputDir, file.name),
			);
		await fs.writeFile(markerPath, marker);
		console.log(`Prepared DXC ${asset.version} for ${assetArch}`);
	} else console.log(`Using cached DXC ${asset.version} for ${assetArch}`);

	const profileDirs = [
		path.join(targetDir, "debug"),
		path.join(targetDir, "release"),
	];
	if (process.env.RUST_TARGET_TRIPLE)
		for (const profile of ["debug", "release"])
			profileDirs.push(
				path.join(targetDir, process.env.RUST_TARGET_TRIPLE, profile),
			);

	for (const profileDir of profileDirs) {
		await fs.mkdir(profileDir, { recursive: true });
		for (const file of files.filter((file) => file.runtime))
			await fs.copyFile(
				path.join(outputDir, file.name),
				path.join(profileDir, file.name),
			);
	}
	console.log("Copied DXC DLLs to target profile directories");
}

async function extractWindowsZip(archivePath, destinationDir) {
	await fs.rm(destinationDir, { recursive: true, force: true }).catch(() => {});
	await execFile(
		"powershell.exe",
		[
			"-NoProfile",
			"-NonInteractive",
			"-Command",
			"$ErrorActionPreference = 'Stop'; Add-Type -AssemblyName System.IO.Compression.FileSystem; [System.IO.Compression.ZipFile]::ExtractToDirectory($env:JIANKU_ZIP_SRC, $env:JIANKU_ZIP_DST)",
		],
		{
			env: {
				...process.env,
				JIANKU_ZIP_SRC: archivePath,
				JIANKU_ZIP_DST: destinationDir,
			},
		},
	);
}

async function downloadVerifiedAsset(asset) {
	const archivePath = path.join(targetDir, asset.name);
	if (!(await fileExists(archivePath))) {
		const response = await fetch(asset.url);
		if (!response.ok)
			throw new Error(
				`Failed to download ${asset.name}: HTTP ${response.status}`,
			);
		await fs.writeFile(archivePath, Buffer.from(await response.arrayBuffer()));
		console.log(`Downloaded ${asset.name}`);
	} else console.log(`Using cached ${asset.name}`);

	const actualHash = createHash("sha256")
		.update(await fs.readFile(archivePath))
		.digest("hex");
	if (actualHash !== asset.sha256) {
		await fs.rm(archivePath, { force: true });
		throw new Error(
			`${asset.name} SHA-256 mismatch: got ${actualHash}, expected ${asset.sha256}; removed invalid cached archive`,
		);
	}

	return archivePath;
}

async function writeFileIfChanged(filePath, contents) {
	const currentContents = await fs
		.readFile(filePath, "utf-8")
		.catch(() => undefined);

	if (currentContents !== contents) await fs.writeFile(filePath, contents);
}

async function signMacOSDylib(filePath) {
	const signId = env.APPLE_SIGNING_IDENTITY || "-";
	const keychain = env.APPLE_KEYCHAIN ? `--keychain ${env.APPLE_KEYCHAIN}` : "";
	const timestamp = signId === "-" ? "" : "--timestamp";

	await exec(
		`codesign ${keychain} ${timestamp} -s "${signId}" -f "${filePath}"`,
	);
}

async function fileExists(path) {
	return await fs
		.access(path)
		.then(() => true)
		.catch(() => false);
}

async function writeLinuxTauriConfig(sonameLibs) {
	const pluginName = "libasound_module_pcm_pulse.so";
	const pluginDirectories = [
		`/usr/lib/${arch}-linux-gnu/alsa-lib`,
		"/usr/lib64/alsa-lib",
		"/usr/lib/alsa-lib",
	];
	let pulsePlugin;
	for (const directory of pluginDirectories) {
		const candidate = path.join(directory, pluginName);
		if (await fileExists(candidate)) {
			pulsePlugin = candidate;
			break;
		}
	}
	if (!pulsePlugin) {
		throw new Error(
			"The ALSA PulseAudio plugin is required for Linux bundles. Install libasound2-plugins (Debian/Ubuntu), alsa-plugins-pulseaudio (Fedora), or alsa-plugins (Arch).",
		);
	}
	const appimageLibDir = path.join(
		__root,
		"target/native-deps/cap-appimage-libs",
	);
	await fs.mkdir(appimageLibDir, { recursive: true });
	await fs.copyFile(pulsePlugin, path.join(appimageLibDir, pluginName));

	const configPath = path.join(
		__root,
		"apps",
		"desktop",
		"src-tauri",
		"tauri.linux.conf.json",
	);
	const baseConfig = JSON.parse(
		await fs.readFile(
			path.join(path.dirname(configPath), "tauri.conf.json"),
			"utf8",
		),
	);
	const config = createLinuxBundleConfig(
		sonameLibs,
		baseConfig.bundle.linux.deb.files,
		baseConfig.bundle.linux.deb.depends,
	);

	await writeFileIfChanged(
		configPath,
		`${JSON.stringify(config, null, "\t")}\n`,
	);
	console.log(
		`Generated Linux Tauri package configs with ${sonameLibs.length} shared libraries`,
	);
}

async function missingFiles(dir, names) {
	if (!(await fileExists(dir))) return names;

	const present = new Set(await fs.readdir(dir));
	return names.filter((name) => !present.has(name));
}

const MIN_MSVC_VERSION = [17, 12];

async function ensureMsvcVersion(
	component = "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
) {
	const programFilesX86 =
		process.env["ProgramFiles(x86)"] || "C:\\Program Files (x86)";
	const vswherePath = path.join(
		programFilesX86,
		"Microsoft Visual Studio",
		"Installer",
		"vswhere.exe",
	);

	if (!(await fileExists(vswherePath))) {
		throw new Error(
			`Visual Studio Installer not found at ${vswherePath}. ` +
				`Install "Visual Studio 2022 Build Tools" ${MIN_MSVC_VERSION[0]}.${MIN_MSVC_VERSION[1]} ` +
				`or newer with the "${component}" component, ` +
				`then re-run bun run dev.`,
		);
	}

	const { stdout } = await execFile(vswherePath, [
		"-latest",
		"-products",
		"*",
		"-requires",
		component,
		"-property",
		"installationVersion",
	]);

	const raw = stdout.trim();
	if (!raw) {
		throw new Error(
			`No Visual Studio 2022 installation with MSVC v143 was found. ` +
				`Install "Visual Studio 2022 Build Tools" ${MIN_MSVC_VERSION[0]}.${MIN_MSVC_VERSION[1]} ` +
				`or newer with the "MSVC v143 - VS 2022 C++ x64/x86 build tools" component, ` +
				`then re-run bun run dev.`,
		);
	}

	const parts = raw.split(".").map((n) => Number.parseInt(n, 10) || 0);
	const [major, minor] = parts;
	const isAtLeast =
		major > MIN_MSVC_VERSION[0] ||
		(major === MIN_MSVC_VERSION[0] && minor >= MIN_MSVC_VERSION[1]);

	if (!isAtLeast) {
		throw new Error(
			`Visual Studio 2022 Build Tools ${major}.${minor} is too old (full: ${raw}).\n` +
				`Cap requires ${MIN_MSVC_VERSION[0]}.${MIN_MSVC_VERSION[1]} or newer because the prebuilt ONNX Runtime ` +
				`shipped by the 'ort' crate references vectorized-algorithm symbols ` +
				`(e.g. __std_find_last_of_trivial_pos_*, __std_remove_8) that only exist in vcruntime140_1.lib from MSVC 14.42+.\n` +
				`\nUpdate via the Visual Studio Installer, or from an elevated PowerShell:\n` +
				`  winget upgrade --id Microsoft.VisualStudio.2022.BuildTools\n` +
				`After updating, run: cargo clean -p cap-desktop && bun run dev:windows\n`,
		);
	}

	console.log(`MSVC toolchain ${major}.${minor} OK (full: ${raw})`);
}

async function findExecutable(name) {
	const command = process.platform === "win32" ? "where.exe" : "which";

	return await execFile(command, [name])
		.then(({ stdout }) => stdout.trim().split(/\r?\n/).find(Boolean) ?? null)
		.catch(() => null);
}

async function canUseSccache(sccachePath) {
	const rustcPath = env.RUSTC || (await findExecutable("rustc")) || "rustc";
	const probeDir = await fs.mkdtemp(path.join(targetDir, "sccache-probe-"));
	const probePath = path.join(probeDir, "lib.rs");

	try {
		await fs.writeFile(probePath, "fn main() {}\n");
		await execFile(sccachePath, [
			rustcPath,
			probePath,
			"--crate-name",
			"___",
			"--print=file-names",
			"--crate-type",
			"bin",
			"--crate-type",
			"rlib",
			"--crate-type",
			"dylib",
			"--crate-type",
			"cdylib",
			"--crate-type",
			"staticlib",
			"--print=sysroot",
			"--print=split-debuginfo",
			"--print=crate-name",
			"--print=cfg",
			"-Wwarnings",
		]);
		return true;
	} catch (error) {
		const stderr = typeof error.stderr === "string" ? error.stderr.trim() : "";
		const message = stderr || (error instanceof Error ? error.message : "");
		const detail = message.split(/\r?\n/).find(Boolean);

		if (detail)
			console.log(`sccache at ${sccachePath} failed rustc probe: ${detail}`);
		else console.log(`sccache at ${sccachePath} failed rustc probe`);

		console.log("Using rustc directly");
		return false;
	} finally {
		await fs.rm(probeDir, { recursive: true, force: true });
	}
}
