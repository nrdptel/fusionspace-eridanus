// Draws the app's icon at every size its three systems ask for, into `apps/desktop/icons/`:
// `node scripts/icons.mjs`. It is a plain drawing of a rocket, a stand-in: the product system keeps
// its own marks out of builds, and which icon ships is the maintainer's choice.
import { chromium } from '@playwright/test';
import { writeFileSync } from 'node:fs';

const target = new URL('../../desktop/icons/', import.meta.url);

// On a 1024 grid, all of it inside macOS's 824 square, whose corners it rounds as that system does.
const ICON = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="100%" height="100%">
  <rect x="100" y="100" width="824" height="824" rx="185" fill="#F3F4F7" stroke="#0B0F1C" stroke-width="16"/>
  <g fill="#FFFFFF" stroke="#0B0F1C" stroke-width="36" stroke-linejoin="miter">
    <path d="M432 556 L306 706 L306 812 L432 764 Z M592 556 L718 706 L718 812 L592 764 Z"/>
    <path d="M432 430 C442 340 480 250 512 206 C544 250 582 340 592 430 L592 764 L432 764 Z"/>
    <path d="M432 430 L592 430" fill="none"/>
  </g>
</svg>`;

const browser = await chromium.launch();
const page = await browser.newPage();
async function png(size) {
  await page.setViewportSize({ width: size, height: size });
  await page.setContent(`<style>*{margin:0}svg{display:block}</style>${ICON}`);
  return page.screenshot({ omitBackground: true });
}

/** Windows: a table of entries, then a PNG for each. */
async function ico(sizes) {
  const images = [];
  for (const size of sizes) images.push([size, await png(size)]);
  const head = Buffer.alloc(6 + 16 * images.length);
  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(images.length, 4);
  let at = head.length;
  images.forEach(([size, image], index) => {
    const entry = 6 + 16 * index;
    head.writeUInt8(size % 256, entry); // 256 is written 0.
    head.writeUInt8(size % 256, entry + 1);
    head.writeUInt16LE(1, entry + 4);
    head.writeUInt16LE(32, entry + 6);
    head.writeUInt32LE(image.length, entry + 8);
    head.writeUInt32LE(at, entry + 12);
    at += image.length;
  });
  return Buffer.concat([head, ...images.map(([, image]) => image)]);
}

/** macOS: a PNG for each size, each under its four-letter name. */
async function icns(sizes) {
  const parts = [];
  for (const [name, size] of sizes) {
    const image = await png(size);
    const head = Buffer.alloc(8);
    head.write(name, 'latin1');
    head.writeUInt32BE(8 + image.length, 4);
    parts.push(head, image);
  }
  const body = Buffer.concat(parts);
  const head = Buffer.alloc(8);
  head.write('icns', 'latin1');
  head.writeUInt32BE(8 + body.length, 4);
  return Buffer.concat([head, body]);
}

writeFileSync(new URL('icon.png', target), await png(512));
writeFileSync(new URL('icon.ico', target), await ico([16, 24, 32, 48, 64, 256]));
writeFileSync(
  new URL('icon.icns', target),
  await icns([['icp4', 16], ['icp5', 32], ['ic07', 128], ['ic08', 256], ['ic09', 512], ['ic10', 1024]]),
);
await browser.close();
