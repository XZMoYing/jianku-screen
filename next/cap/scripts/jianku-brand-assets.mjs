import { spawnSync } from "node:child_process";
import { copyFile, mkdir, readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import sharp from "sharp";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const brand = path.resolve(root, "../../assets/branding");
const iconsRoot = path.join(root, "apps/desktop/src-tauri/icons");
const icons = path.join(iconsRoot, "jianku");
const assetsDir = path.join(root, "apps/desktop/src-tauri/assets");
const logo = path.join(brand, "jianku-next-icon.png");

function encodeBmp24(rgba, width, height) {
	const rowStride = Math.ceil((width * 3) / 4) * 4;
	const pixelBytes = rowStride * height;
	const headerBytes = 54;
	const buf = Buffer.alloc(headerBytes + pixelBytes);
	buf.write("BM", 0, "ascii");
	buf.writeUInt32LE(buf.length, 2);
	buf.writeUInt32LE(headerBytes, 10);
	buf.writeUInt32LE(40, 14);
	buf.writeInt32LE(width, 18);
	buf.writeInt32LE(height, 22);
	buf.writeUInt16LE(1, 26);
	buf.writeUInt16LE(24, 28);
	buf.writeUInt32LE(pixelBytes, 34);
	buf.writeInt32LE(2835, 38);
	buf.writeInt32LE(2835, 42);
	for (let y = 0; y < height; y += 1) {
		const srcY = height - 1 - y;
		const dstRow = headerBytes + y * rowStride;
		for (let x = 0; x < width; x += 1) {
			const src = (srcY * width + x) * 4;
			const a = rgba[src + 3] / 255;
			const r = Math.round(rgba[src] * a + 244 * (1 - a));
			const g = Math.round(rgba[src + 1] * a + 243 * (1 - a));
			const b = Math.round(rgba[src + 2] * a + 239 * (1 - a));
			const dst = dstRow + x * 3;
			buf[dst] = b;
			buf[dst + 1] = g;
			buf[dst + 2] = r;
		}
	}
	return buf;
}

async function writeBrandedBmp(filePath, width, height, svgOverlay, iconOpts) {
	const iconBuf = await sharp(logo)
		.resize(iconOpts.size, iconOpts.size, { fit: "contain" })
		.png()
		.toBuffer();
	const raw = await sharp(Buffer.from(svgOverlay))
		.composite([{ input: iconBuf, left: iconOpts.left, top: iconOpts.top }])
		.ensureAlpha()
		.raw()
		.toBuffer();
	await writeFile(filePath, encodeBmp24(raw, width, height));
}

const cutout = await sharp(
	path.join(brand, "jianku-next-icon-vermilion-generated.png"),
)
	.extract({ left: 104, top: 105, width: 1047, height: 1042 })
	.resize(934, 925, { fit: "fill" })
	.png()
	.toBuffer();
const opaqueTile = await sharp({
	create: {
		width: 934,
		height: 925,
		channels: 4,
		background: { r: 244, g: 243, b: 239, alpha: 1 },
	},
})
	.composite([{ input: cutout }])
	.png()
	.toBuffer();
const masked = await sharp(opaqueTile)
	.composite([
		{
			input: await readFile(path.join(brand, "jianku-next-icon-mask.svg")),
			blend: "dest-in",
		},
	])
	.png()
	.toBuffer();
const tile = await sharp(masked).resize(860, 852).png().toBuffer();
await sharp({
	create: {
		width: 1024,
		height: 1024,
		channels: 4,
		background: { r: 0, g: 0, b: 0, alpha: 0 },
	},
})
	.composite([{ input: tile, left: 82, top: 86 }])
	.png()
	.toFile(logo);

const result = spawnSync(
	path.join(root, "node_modules/.bin/tauri"),
	["icon", logo, "--output", icons],
	{ cwd: root, stdio: "inherit" },
);
if (result.error) throw result.error;
if (result.status !== 0) process.exit(result.status ?? 1);

await sharp(logo)
	.resize(256, 256)
	.png()
	.toFile(path.join(root, "apps/desktop/src/assets/branding/logo.png"));

await copyFile(
	path.join(brand, "jianku-next-tray.svg"),
	path.join(icons, "tray.svg"),
);
await sharp(await readFile(path.join(icons, "tray.svg")), { density: 216 })
	.resize(54, 54)
	.png()
	.toFile(path.join(icons, "tray.png"));

await sharp(logo)
	.resize(32, 32, { fit: "contain" })
	.png()
	.toFile(path.join(icons, "tray-windows.png"));
await sharp(logo)
	.resize(32, 32, { fit: "contain" })
	.composite([
		{
			input: Buffer.from(
				`<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><circle cx="24" cy="24" r="7" fill="#D13212" stroke="#F4F3EF" stroke-width="2"/></svg>`,
			),
		},
	])
	.png()
	.toFile(path.join(icons, "tray-windows-stop.png"));

const syncToRootIcons = [
	"32x32.png",
	"64x64.png",
	"128x128.png",
	"128x128@2x.png",
	"Square30x30Logo.png",
	"Square44x44Logo.png",
	"Square71x71Logo.png",
	"Square89x89Logo.png",
	"Square107x107Logo.png",
	"Square142x142Logo.png",
	"Square150x150Logo.png",
	"Square284x284Logo.png",
	"Square310x310Logo.png",
	"StoreLogo.png",
	"icon.icns",
	"icon.ico",
	"icon.png",
];
for (const name of syncToRootIcons) {
	await copyFile(path.join(icons, name), path.join(iconsRoot, name));
}
await mkdir(path.join(iconsRoot, "macos"), { recursive: true });
await copyFile(
	path.join(icons, "icon.icns"),
	path.join(iconsRoot, "macos/icon.icns"),
);
await copyFile(
	path.join(icons, "icon.png"),
	path.join(iconsRoot, "macos/icon.png"),
);
await copyFile(
	path.join(icons, "tray-windows.png"),
	path.join(iconsRoot, "tray-default-icon.png"),
);

await writeBrandedBmp(
	path.join(assetsDir, "jianku-nsis-header.bmp"),
	332,
	126,
	`<svg xmlns="http://www.w3.org/2000/svg" width="332" height="126">
		<rect width="332" height="126" fill="#F4F3EF"/>
		<rect y="122" width="332" height="4" fill="#D13212"/>
		<rect x="24" y="42" width="6" height="42" rx="3" fill="#D13212"/>
		<text x="42" y="61" font-family="sans-serif" font-size="18" font-weight="700" fill="#191A1C">Jianku Screen Next</text>
		<text x="42" y="81" font-family="sans-serif" font-size="11" fill="#66676B">Local recording · editing · live stage</text>
	</svg>`,
	{ size: 84, left: 230, top: 19 },
);

await writeBrandedBmp(
	path.join(assetsDir, "jianku-nsis-sidebar.bmp"),
	164,
	314,
	`<svg xmlns="http://www.w3.org/2000/svg" width="164" height="314">
		<defs>
			<linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">
				<stop offset="0%" stop-color="#191A1C"/>
				<stop offset="100%" stop-color="#282A2E"/>
			</linearGradient>
		</defs>
		<rect width="164" height="314" fill="url(#bg)"/>
		<rect y="0" width="164" height="4" fill="#D13212"/>
		<circle cx="82" cy="126" r="54" fill="#FFFFFF" fill-opacity="0.06"/>
		<text x="82" y="218" text-anchor="middle" font-family="sans-serif" font-size="15" font-weight="700" fill="#F4F3EF">Jianku Screen</text>
		<text x="82" y="238" text-anchor="middle" font-family="sans-serif" font-size="13" font-weight="600" fill="#FF6644">Next</text>
		<text x="82" y="266" text-anchor="middle" font-family="sans-serif" font-size="9.5" fill="#B8BAC0">Record · Edit · Present</text>
	</svg>`,
	{ size: 88, left: 38, top: 82 },
);

await writeBrandedBmp(
	path.join(assetsDir, "jianku-wix-banner.bmp"),
	1071,
	126,
	`<svg xmlns="http://www.w3.org/2000/svg" width="1071" height="126">
		<rect width="1071" height="126" fill="#F4F3EF"/>
		<rect y="122" width="1071" height="4" fill="#D13212"/>
		<rect x="40" y="42" width="7" height="42" rx="3.5" fill="#D13212"/>
		<text x="64" y="61" font-family="sans-serif" font-size="22" font-weight="700" fill="#191A1C">Jianku Screen Next</text>
		<text x="64" y="84" font-family="sans-serif" font-size="13" fill="#66676B">Local recording, AI-assisted editing and live presentation</text>
	</svg>`,
	{ size: 88, left: 944, top: 17 },
);

await writeBrandedBmp(
	path.join(assetsDir, "jianku-wix-dialog.bmp"),
	1071,
	678,
	`<svg xmlns="http://www.w3.org/2000/svg" width="1071" height="678">
		<defs>
			<linearGradient id="dlg" x1="0" y1="0" x2="1" y2="1">
				<stop offset="0%" stop-color="#191A1C"/>
				<stop offset="100%" stop-color="#282A2E"/>
			</linearGradient>
		</defs>
		<rect width="1071" height="678" fill="#F4F3EF"/>
		<rect width="368" height="678" fill="url(#dlg)"/>
		<rect width="368" height="6" fill="#D13212"/>
		<circle cx="184" cy="246" r="108" fill="#FFFFFF" fill-opacity="0.06"/>
		<text x="184" y="424" text-anchor="middle" font-family="sans-serif" font-size="28" font-weight="700" fill="#F4F3EF">Jianku Screen</text>
		<text x="184" y="460" text-anchor="middle" font-family="sans-serif" font-size="24" font-weight="600" fill="#FF6644">Next</text>
		<text x="184" y="508" text-anchor="middle" font-family="sans-serif" font-size="14" fill="#B8BAC0">Local Recording · Editing · Live Stage</text>
	</svg>`,
	{ size: 172, left: 98, top: 160 },
);
