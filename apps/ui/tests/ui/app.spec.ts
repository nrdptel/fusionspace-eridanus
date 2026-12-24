// M9.1a's tasks in a browser, on the built page and the real engine as WebAssembly: 1 (open the
// Level 1 guide's rocket and read its apogee and range), 6 (its margin, its CG and CP) and 12 (a
// damaged file, with nothing else lost).
import AxeBuilder from '@axe-core/playwright';
import { expect, test, type Locator, type Page } from '@playwright/test';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { crossed, cut, strips, whole } from './safe';

const fixtures = join(import.meta.dirname, '../../../../validation/fixtures/ork');
const LEVEL_1 = join(fixtures, 'guides/level-1.ork');

/** Opens files through the page's own button and the browser's dialog. */
async function open(page: Page, file: string | { name: string; mimeType: string; buffer: Buffer }) {
  const dialog = page.waitForEvent('filechooser');
  await page.getByRole('button', { name: 'Open…' }).click();
  await (await dialog).setFiles(file);
}

const apogee = (page: Page) => page.locator('.readout[data-large] .number');
const ranged = (page: Page) => page.locator('[data-range=given]');

/** Everything a flight brings is on screen: the ranges, and the labels on the drawing. */
async function flown(page: Page) {
  await expect(ranged(page)).toBeVisible();
  await expect(page.locator('[data-side-view] text')).toHaveCount(3);
}

/** What went wrong in the page behind a test's back: a throw, an error or a warning it logged. */
let wrong: string[] = [];

test.beforeEach(async ({ page }) => {
  wrong = [];
  // Offline from the first answer: nothing but the page's own files is ever asked for.
  page.on('request', (request) => {
    const { hostname, protocol } = new URL(request.url());
    if (hostname !== '127.0.0.1' && protocol !== 'blob:') wrong.push(`asked for ${request.url()}`);
  });
  page.on('pageerror', (error) => wrong.push(String(error)));
  page.on('console', (message) => {
    // The one thing let by: the driver's remark that reading pixels back, as these tests do, is slow.
    if (message.text().includes('GPU stall due to ReadPixels')) return;
    if (['error', 'warning'].includes(message.type())) wrong.push(message.text().slice(0, 400));
  });
  await page.goto('/');
  // Drawn once the engine has answered: a test that loads the page again never cuts its load short.
  await expect(page.locator('.window')).toBeVisible();
});

test.afterEach(() => expect(wrong).toEqual([]));

test('task 1: a design opens, and its apogee and range are there to read', async ({ page }) => {
  let clicks = 0;
  await page.exposeFunction('clicked', () => (clicks += 1));
  await page.evaluate(() => addEventListener('click', () => (window as never as { clicked(): void }).clicked(), true));
  await open(page, LEVEL_1);
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Level 1 guide rocket');
  // `hpr sim`'s own figures for this file: 1065.1 m, 915.9 to 1281.4 m and 988.3 to 1139.4 m.
  await expect(apogee(page)).toHaveText(/^1,065\sm AGL$/);
  await expect(ranged(page)).toContainText(/90% range 915–1,282\sm/);
  await expect(ranged(page)).toContainText(/50% range 988–1,140\sm/);
  // No range without the count of real flights such a range held.
  await expect(ranged(page)).toContainText('Of 60 logged flights, 50 fell inside such a 90% range');
  await expect(ranged(page)).toContainText('18 fell inside such a 50% range');
  await expect(page.getByRole('heading', { name: 'How far to trust it' })).toBeVisible();
  expect(clicks).toBeLessThanOrEqual(7);
});

test('task 6: the margin, the CG and the CP, in numbers and on the drawing', async ({ page }) => {
  await page.getByRole('button', { name: 'Open the example rocket' }).click();
  const margin = page.locator('.readout', { hasText: 'Static margin' });
  // `hpr sim`'s own figures for it: 1.63 on the pad, 1.69 off the rail, 0.811 m and 0.923 m, 26.3 m/s.
  await expect(margin).toContainText(/1\.63\s*cal/);
  // The pad's figure is the large one, with the other two under it.
  await expect(margin.getByRole('heading')).toHaveText('Static margin, on the pad');
  await expect(margin).toContainText(/1\.69\scal off the rail/);
  await expect(margin).toContainText(/Least in flight 1\.69\scal, at 0\.1\ss/);
  // The pad's figure likely reads high with a motor known by its catalog data, and says so in the open.
  await expect(margin.locator('b')).toHaveText(/^May read high: on 54 to 98 mm motors .* 0\.01 to 0\.30 cal high/);
  // The rail speed reads high without rail buttons, and says so where it stands.
  await expect(page.locator('.readout', { hasText: 'Speed off the rail' })).toContainText('At most: no rail button');
  await expect(page.locator('.readout', { hasText: 'Speed off the rail' })).toContainText(/26\.3\sm\/s/);
  const [, cg, cp] = /CG ([\d,]+)\smm, CP ([\d,]+)\smm/.exec(await margin.innerText()) ?? [];
  expect([cg, cp]).toEqual(['811', '923']);
  const picture = page.getByRole('img', { name: /Side view/ });
  await expect(picture).toContainText(`CG ${cg}`);
  await expect(picture).toContainText(`CP ${cp}`);
  // The marks stand where the numbers say, to a pixel, on one scale with the whole rocket.
  const at = await page.evaluate(() => {
    const middle = (item: Element) => {
      const { left, right } = item.getBoundingClientRect();
      return (left + right) / 2;
    };
    const [cg, cp] = [...document.querySelectorAll('.mark')].map(middle);
    const { left, right } = document.querySelector('.dimension')!.getBoundingClientRect();
    return { cg: (cg! - left) / (right - left), cp: (cp! - left) / (right - left) };
  });
  // The dimension runs from the nose tip to the airframe's aft end: 1.18 m.
  await expect(picture).toContainText('1,180');
  expect(Math.abs(at.cg * 1180 - Number(cg!.replace(',', '')))).toBeLessThan(2);
  expect(Math.abs(at.cp * 1180 - Number(cp!.replace(',', '')))).toBeLessThan(2);
});

test('task 12: a damaged file says what, why and what to do, and nothing else is lost', async ({ page }) => {
  await open(page, LEVEL_1);
  await flown(page);
  const panes = page.locator('.panes .scroll');
  const before = await panes.allInnerTexts();
  const bytes = readFileSync(LEVEL_1);
  await open(page, { name: 'half.ork', mimeType: '', buffer: bytes.subarray(0, bytes.length / 2) });
  const alert = page.getByRole('alert');
  await expect(alert).toContainText('Can’t open half.ork');
  await expect(alert).toContainText('save it again');
  await whole(page);
  expect(before.join().length).toBeGreaterThan(200);
  expect(await panes.allInnerTexts()).toEqual(before);
  await alert.getByRole('button', { name: 'Close' }).click();
  await expect(alert).toBeHidden();
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Level 1 guide rocket');
});

test('a design that opens and can’t be drawn leaves nothing of the one before', async ({ page }) => {
  await open(page, LEVEL_1);
  await flown(page);
  const lug = (index: number) => `<launchlug><name>Lug</name><id>lug-${index}</id>
    <axialoffset method="top">0.2</axialoffset><instancecount>64</instancecount>
    <instanceseparation>0.001</instanceseparation><length>0.01</length><radius>0.005</radius>
    <thickness>0.001</thickness><material type="bulk" density="680.0">Cardboard</material></launchlug>`;
  const text = readFileSync(LEVEL_1, 'utf8')
    .replace('Level 1 guide rocket', 'Too many lugs')
    .replace('<trapezoidfinset>', `${Array.from({ length: 400 }, (_, index) => lug(index)).join('')}$&`);
  await open(page, { name: 'lugs.ork', mimeType: '', buffer: Buffer.from(text) });
  await expect(page.getByRole('heading', { level: 1 })).toHaveText('Too many lugs');
  await expect(page.locator('.result .problem')).toContainText('more than the app draws');
  await expect(page.locator('[data-side-view]')).toHaveCount(0);
  await expect(page.getByRole('treeitem')).toHaveCount(0);
  await expect(page.locator('.status')).not.toContainText('at liftoff');
  await expect(apogee(page)).toHaveCount(0);
});

test('the file asked for last is the one that stays', async ({ page }) => {
  // The example is slow to come, and another file is opened before it does.
  let give = () => {};
  const held = new Promise<void>((resolve) => (give = resolve));
  await page.route(/level-1.*\.ork$/, async (route) => {
    await held;
    await route.continue();
  });
  await page.getByRole('button', { name: 'Open the example rocket' }).click();
  await open(page, join(fixtures, 'loft-demo/demo-quirks.ork'));
  const title = page.getByRole('heading', { level: 1 });
  await expect(title).toHaveText(/^Quirks/);
  const came = page.waitForResponse(/level-1.*\.ork$/);
  give();
  await (await came).finished();
  await page.waitForTimeout(500);
  await expect(title).toHaveText(/^Quirks/);
  await expect(page.locator('.problem')).toHaveCount(1);
});

test('an unstable rocket gets no height, and the reason in its place', async ({ page }) => {
  const stubs = readFileSync(LEVEL_1, 'utf8').replace('<height>0.075</height>', '<height>0.004</height>');
  await open(page, { name: 'stubs.ork', mimeType: '', buffer: Buffer.from(stubs) });
  const result = page.locator('.result');
  await expect(result.getByText('Not a prediction', { exact: true })).toBeVisible();
  await expect(apogee(page)).toHaveCount(0);
  await expect(result).not.toContainText('AGL');
  await expect(result).not.toContainText('Top speed');
  await expect(page.locator('[data-range]')).toHaveCount(0);
  await expect(result.locator('.notes')).toContainText('unstable');
  await whole(page);
  if (process.env.CAPTURES) await page.screenshot({ path: join(process.env.CAPTURES, 'unstable.png') });
});

test('with rail buttons, the speed with one guide left stands under the speed off the rail', async ({ page }) => {
  const button = (id: string, fromAftM: number) => `<railbutton><name>Button</name><id>${id}</id>
    <axialoffset method="bottom">-${fromAftM}</axialoffset><outerdiameter>0.01</outerdiameter>
    <innerdiameter>0.006</innerdiameter><height>0.007</height></railbutton>`;
  const guided = readFileSync(LEVEL_1, 'utf8').replace('<trapezoidfinset>', `${button('fore', 0.5)}${button('aft', 0.05)}$&`);
  await open(page, { name: 'guided.ork', mimeType: '', buffer: Buffer.from(guided) });
  await flown(page);
  const speed = page.locator('.readout', { hasText: 'Speed off the rail' });
  await expect(speed).toContainText(/\d+\.\d\sm\/s with one guide left\. 1\.50?\sm of rail/);
  await expect(speed).not.toContainText('At most');
  const [off, left] = [...(await speed.innerText()).matchAll(/([\d.]+)\sm\/s/g)].map(([, shown]) => Number(shown));
  expect(left).toBeGreaterThan(0);
  expect(left).toBeLessThan(off!);
  await whole(page);
  if (process.env.CAPTURES) await page.screenshot({ path: join(process.env.CAPTURES, 'one-guide-left.png') });
});

for (const size of [{ width: 1440, height: 900 }, { width: 1024, height: 600 }, { width: 390, height: 844 }]) {
  test(`a name and a size far past any rocket’s push nothing out of place at ${size.width} by ${size.height}`, async ({ page }) => {
    await page.setViewportSize(size);
    const level1 = readFileSync(LEVEL_1, 'utf8');
    const mine = async (name: string, text: string) => {
      expect(text).not.toBe(level1);
      await open(page, { name, mimeType: '', buffer: Buffer.from(text) });
    };
    await mine('named.ork', level1.replaceAll('Level 1 guide rocket', 'A long name '.repeat(400)));
    await flown(page);
    await expect(page.getByRole('heading', { level: 1 })).toHaveText(/^A long name .*…$/);
    await whole(page);
    // The name leaves the drawing and the result their room.
    expect((await page.locator('.toolbar').boundingBox())!.height).toBeLessThan(200);

    await mine('long.ork', level1.replace(/(<bodytube>[^]*?<length>)[^<]*</, '$11e300<'));
    await expect(page.locator('.result .problem')).toContainText('didn’t fly');
    await expect(page.locator('[data-side-view]')).toContainText('e+303');
    await whole(page);

    // Too heavy for its motor: why there is no apogee, and what to do about it.
    await mine('heavy.ork', level1.replace(/(<parachute>[^]*?)<\/parachute>/, '$1<overridemass>1e6</overridemass></parachute>'));
    const none = page.locator('[data-apogee=none]');
    await expect(none).toContainText('its motor doesn’t lift it');
    await expect(none).toContainText('Check the masses and sizes');
    await whole(page);
  });
}

test('a file set to fly another launch says so above the figures it changes', async ({ page }) => {
  const leaning = readFileSync(join(fixtures, 'rod-flights/rod-20-east.ork'), 'utf8');
  const windy = leaning.replace('<windaverage>0.0<', '<windaverage>4.2<').replace('<launchaltitude>0.0<', '<launchaltitude>1401.0<');
  await open(page, { name: 'own.ork', mimeType: '', buffer: Buffer.from(windy) });
  const own = page.locator('[data-own-launch]');
  await expect(own).toContainText('a rod of 1.00\u00a0m, a lean of 20.0°, a site at 1,401\u00a0m, a wind of 4.2\u00a0m/s');
  // It stands over the speed off the rail, which that shorter rod would lower.
  const speed = page.locator('.readout', { hasText: 'Speed off the rail' });
  const [first, second] = [await own.boundingBox(), await speed.boundingBox()];
  expect(first!.y + first!.height).toBeLessThanOrEqual(second!.y);
  await flown(page);
  await whole(page);
  if (process.env.CAPTURES) await page.screenshot({ path: join(process.env.CAPTURES, 'own-launch.png') });
  await open(page, LEVEL_1);
  await flown(page);
  await expect(own).toHaveCount(0);
});

test('of several launches in a file, the ones that take most from the rocket are named', async ({ page }) => {
  const one = readFileSync(join(fixtures, 'rod-flights/rod-20-east.ork'), 'utf8');
  const [simulation] = /<simulation [^]*?<\/simulation>/.exec(one)!;
  const flying = (rod: string, lean: string, wind: string) =>
    simulation
      .replace('<launchrodlength>1.0<', `<launchrodlength>${rod}<`)
      .replace('<launchrodangle>20.0<', `<launchrodangle>${lean}<`)
      .replace('<windaverage>0.0<', `<windaverage>${wind}<`);
  const several = one.replace(simulation, [flying('1.2', '5.0', '2.0'), flying('1.0', '3.0', '6.0'), flying('0.9', '10.0', '4.0')].join(''));
  await open(page, { name: 'several.ork', mimeType: '', buffer: Buffer.from(several) });
  await expect(page.locator('[data-own-launch]')).toContainText(
    'a rod of 0.90\u00a0m, 1.00\u00a0m or 1 more, a lean of 10.0°, 5.0° or 1 more, a wind of 6.0\u00a0m/s, 4.0\u00a0m/s or 1 more',
  );
  await flown(page);
  await whole(page);
});

test('a design none of whose motors fits says which part is wrong, and gives no height', async ({ page }) => {
  await open(page, join(fixtures, 'loft-demo/demo-multi-config.ork'));
  const refused = page.locator('.result .problem');
  await expect(refused).toContainText('wider than the mount');
  await expect(refused).toContainText('Change what the reason names');
  await expect(apogee(page)).toHaveCount(0);
  await whole(page);
});

test('the keyboard goes on from the design it opened', async ({ page }) => {
  await page.getByRole('button', { name: 'Open the example rocket' }).focus();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('heading', { level: 1 })).toBeFocused();
  await flown(page);
  await whole(page);
  // The outline round the name is whole too.
  const room = await page.getByRole('heading', { level: 1 }).evaluate((title) => {
    const [at, bar] = [title.getBoundingClientRect(), title.closest('.toolbar')!.getBoundingClientRect()];
    return Math.min(at.left - bar.left, at.top - bar.top, bar.bottom - at.bottom);
  });
  expect(room).toBeGreaterThanOrEqual(4);
});

test('a dropped file opens', async ({ page }) => {
  // It takes no one's place: the keyboard stays where the user has it.
  await page.getByLabel('Theme').focus();
  const data = await page.evaluateHandle((bytes) => {
    const carried = new DataTransfer();
    carried.items.add(new File([new Uint8Array(bytes)], 'level-1.ork'));
    return carried;
  }, [...readFileSync(LEVEL_1)]);
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  await page.dispatchEvent('#app', 'dragenter', { dataTransfer: data });
  await expect(page.getByText('Drop a design file')).toBeVisible();
  await page.dispatchEvent('#app', 'drop', { dataTransfer: data });
  await expect(page.getByText('Drop a design file')).toBeHidden();
  await expect(apogee(page)).toContainText('m AGL');
  await expect(page.getByLabel('Theme')).toBeFocused();
});

test('a part is picked in the tree or the drawing, read, and put away with Escape', async ({ page }) => {
  await page.getByRole('button', { name: 'Open the example rocket' }).click();
  const tree = page.getByRole('tree', { name: 'Parts' });
  await tree.getByRole('treeitem').first().focus();
  await page.keyboard.press('End');
  await page.keyboard.press('Home');
  await page.keyboard.press('ArrowDown');
  const second = tree.getByRole('treeitem').nth(1);
  await expect(second).toBeFocused();
  await expect(second).toHaveAttribute('aria-selected', 'true');
  const panel = page.locator('.panel');
  await expect(panel.getByRole('heading')).toHaveText(await second.innerText());
  expect(await panel.locator('dt').count()).toBeLessThanOrEqual(8);
  await page.keyboard.press('Escape');
  await expect(panel).toBeHidden();
  await expect(second).toBeFocused();
  // The last one drawn is the nearest, so nothing hides it.
  await page.locator('.outline:not(.inside)').last().click();
  await expect(panel).toBeVisible();
});

test('units change every number, and are remembered', async ({ page }) => {
  await page.getByRole('button', { name: 'Open the example rocket' }).click();
  await page.getByLabel('Units').selectOption('us');
  await expect(apogee(page)).toContainText('ft AGL');
  await expect(ranged(page)).toBeVisible();
  // No metric unit is left in the result but the trust note's own, and a motor's size, which is
  // sold in millimeters everywhere.
  for (const readout of await page.locator('.readout').allInnerTexts()) {
    expect(readout.replace('54 to 98 mm motors', '')).not.toMatch(/\d\s(m|mm|m\/s)\b/);
  }
  await page.reload();
  await expect(page.getByLabel('Units')).toHaveValue('us');
});

test('both engines keep to one contract: this one', async ({ page }) => {
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  const wrong = await page.evaluate(() => (window as never as { contract(): Promise<string[]> }).contract());
  expect(wrong).toEqual([]);
});

/** A picture of `view` once two in a row are the same. */
async function still(view: Locator) {
  let last = await view.screenshot();
  await expect.poll(async () => {
    const next = await view.screenshot();
    const same = next.equals(last);
    last = next;
    return same;
  }).toBe(true);
  return last;
}

test('3D shows the rocket, and turns it by key', async ({ page }) => {
  await page.getByRole('button', { name: 'Open the example rocket' }).click();
  await page.getByRole('button', { name: '3D' }).click();
  const view = page.getByRole('img', { name: /in 3D/ });
  await expect(view).toBeVisible();
  // Focused and still first, so that only a turn can change the picture after.
  await view.focus();
  let before = await still(view);
  for (const key of ['ArrowUp', 'ArrowRight']) {
    await page.keyboard.press(key);
    await expect.poll(async () => (await view.screenshot()).equals(before), { message: key }).toBe(false);
    before = await still(view);
  }
});

const SCREENS: [string, (page: Page) => Promise<void>][] = [
  ['start', async (page) => {
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  }],
  ['design', async (page) => {
    await open(page, LEVEL_1);
    await flown(page);
  }],
  ['part', async (page) => {
    await open(page, LEVEL_1);
    await flown(page);
    await page.getByRole('treeitem', { name: /fin/i }).first().click();
  }],
  ['design-3d', async (page) => {
    await open(page, LEVEL_1);
    await flown(page);
    await page.getByRole('button', { name: '3D' }).click();
    await expect(page.getByRole('button', { name: 'Turn left' })).toBeVisible();
  }],
  ['notes', async (page) => {
    await open(page, join(fixtures, 'loft-demo/demo-quirks.ork'));
    await expect(page.locator('.result h3, .result .problem').first()).toBeVisible();
    for (const notes of await page.locator('.notes summary').all()) await notes.click();
  }],
  ['file-error', async (page) => {
    await open(page, LEVEL_1);
    await flown(page);
    await open(page, { name: 'half.ork', mimeType: '', buffer: readFileSync(LEVEL_1).subarray(0, 900) });
    await expect(page.getByRole('alert')).toBeVisible();
  }],
  ['about', async (page) => {
    await page.getByRole('button', { name: 'About' }).click();
    await expect(page.getByRole('dialog')).toBeVisible();
  }],
];

// The desktop window, the smallest Linux one, a window at 200% text, and a phone's width. Each is held
// to a window's rounded corners.
const SIZES = [
  { width: 1440, height: 900 },
  { width: 1024, height: 600 },
  { width: 720, height: 450 },
  { width: 390, height: 844 },
];

for (const [name, show] of SCREENS) {
  for (const size of SIZES) {
    test(`${name} at ${size.width} by ${size.height}: nothing cut, and axe finds nothing`, async ({ page, browserName }) => {
      await page.setViewportSize(size);
      for (const theme of ['light', 'dark', 'field']) {
        await page.goto('/');
        await page.getByLabel('Theme').selectOption(theme);
        await show(page);
        await whole(page);
        expect(await crossed(page)).toEqual([]);
        // On a laptop's screen the result is whole, its trust note too, with nothing to scroll.
        if (size.width === 1440 && ['design', 'part', 'design-3d'].includes(name)) {
          await expect(page.locator('.more:visible')).toHaveCount(0);
        }
        if (browserName === 'chromium') {
          const { violations } = await new AxeBuilder({ page }).analyze();
          expect(violations.map(({ id, nodes }) => `${id}: ${nodes[0]?.html}`)).toEqual([]);
          const capture = async (end: string) => {
            if (!process.env.CAPTURES) return;
            await page.screenshot({ path: join(process.env.CAPTURES, `${name}-${size.width}-${theme}${end}.png`) });
          };
          await capture('');
          // Where it scrolls, its middle and its end are held to the same rule.
          const window_ = page.locator('.window > .scroll');
          for (const [part, end] of [[0.45, '-middle'], [1, '-end']] as const) {
            const moved = await window_.evaluate((box, to) => {
              box.scrollTop = to * (box.scrollHeight - box.clientHeight);
              return box.scrollTop > 0;
            }, part);
            if (!moved) break;
            await whole(page);
            await capture(end);
          }
        }
      }
    });
  }
}

for (const [text, size] of [['200%', { width: 1440, height: 900 }], ['225%', { width: 1024, height: 600 }]] as const) {
  test(`text at ${text} wraps and is never cut at ${size.width} by ${size.height}`, async ({ page }) => {
    // There from the first layout, as a user's own setting is.
    await page.route('**/', async (route) => {
      const response = await route.fetch();
      const body = (await response.text()).replace('</head>', `<style>:root{font-size:${text}}</style></head>`);
      await route.fulfill({ response, body });
    });
    await page.setViewportSize(size);
    await page.reload();
    await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
    await whole(page);
    await open(page, LEVEL_1);
    await flown(page);
    await whole(page);
    await page.getByRole('treeitem', { name: /fin/i }).first().click();
    await whole(page);
    expect(await crossed(page)).toEqual([]);
  });
}

for (const size of [...SIZES.slice(1), { width: 1100, height: 440 }]) {
  test(`wherever it is scrolled at ${size.width} by ${size.height}, the strip at the edge covers no more than a line needs`, async ({ page }) => {
    await page.setViewportSize(size);
    await open(page, LEVEL_1);
    await flown(page);
    expect(await strips(page, 5)).toEqual([]);
  });
}

test('the check for a cut label sees one', async ({ page }) => {
  await page.getByRole('button', { name: 'Open the example rocket' }).click();
  await flown(page);
  await whole(page);
  const spoil = (css: string) => page.addStyleTag({ content: css });
  const past = await spoil('.over text { transform: translateX(70vw); }');
  expect((await cut(page)).join()).toContain('passes the drawing’s edge');
  await past.evaluate((style) => (style as HTMLElement).remove());
  await whole(page);
  const narrow = await spoil('.toolbar h1 { width: 60px; flex: none; white-space: nowrap; overflow: hidden; }');
  expect((await cut(page)).join()).toContain('wider than its box');
  await narrow.evaluate((style) => (style as HTMLElement).remove());
  const flush = await spoil('.pane > .scroll { padding-inline: 0; }');
  expect((await cut(page)).join()).toContain('touches its pane’s side');
  expect((await cut(page)).join()).toContain('touches the window’s side');
  await flush.evaluate((style) => (style as HTMLElement).remove());
  await whole(page);
  // A pane too short for its result, with nothing to say so.
  await page.setViewportSize({ width: 1024, height: 500 });
  await page.locator('.notes summary').last().click();
  await whole(page);
  // Whatever the lines' heights, one of these offsets puts the edge through a line.
  const seen = [];
  for (const down of [0, 5, 10, 15]) {
    const bare = await spoil(`.more { display: none !important; } .result > .scroll { padding-top: ${down}px !important; }`);
    seen.push(...(await cut(page)));
    await bare.evaluate((style) => (style as HTMLElement).remove());
  }
  expect(seen.join()).toContain('sliced by the edge');
  await whole(page);
  // Two columns whose lines stand at different heights.
  await page.setViewportSize({ width: 720, height: 450 });
  const columns = await spoil(".panes { grid-template: 'drawing drawing' 'result parts' / 1fr 1fr; }");
  expect((await strips(page, 8)).join()).toMatch(/takes \d+ px, over its/);
  await columns.evaluate((style) => (style as HTMLElement).remove());
  await spoil('.status { position: fixed; left: 0; bottom: 0; padding: 0; }');
  expect((await cut(page, 40)).join()).toContain('under a rounded corner');
});
