import { expect, test, type Page } from '@playwright/test';
import fs from 'node:fs';
import path from 'node:path';

// Rooms are in the GLB but out of its default scene, as Revit's 3D views
// leave them out. The viewer adds them to the model and the IfcSpace category
// shows or hides them: hidden at first in a model that draws other elements.
// Ticking the category must draw them, and unticking must give back the same
// picture. In a model whose spaces outnumber the rest of what it draws they are
// shown, and framed, at first. On the tiny rooms model (MIT, the gallery's),
// staged in public/demos.

const TINY = path.join(process.cwd(), 'public/demos/tiny-2023-4-rooms.rvt');

async function openModel(page: Page, file: string): Promise<void> {
  await page.goto('/');
  await expect(page.locator('#status')).toHaveText(/Ready/);
  await page.locator('#file-input').setInputFiles(file);
  await expect(page.locator('#status')).toHaveText(/Loaded/, { timeout: 600_000 });
}

/**
 * Leaves one mesh outside the `rooms` node of the GLB the page's worker sends,
 * so a building with rooms becomes a space model with one context element. Runs
 * in front of the shipped worker's script (a blob, see worker-failures.spec.ts).
 */
async function keepOneContextMesh(page: Page): Promise<void> {
  const prelude = `(() => {
    const trim = (glb) => {
      const head = new DataView(glb.buffer, glb.byteOffset, glb.byteLength);
      const jsonLength = head.getUint32(12, true);
      const json = JSON.parse(new TextDecoder().decode(glb.subarray(20, 20 + jsonLength)));
      const rooms = json.scenes.find((s) => s.name === 'with rooms').nodes[1];
      const inRooms = new Set();
      const walk = (i) => { inRooms.add(i); (json.nodes[i].children ?? []).forEach(walk); };
      walk(rooms);
      const drawn = json.nodes.filter((n, i) => n.mesh !== undefined && !inRooms.has(i));
      for (const n of drawn.slice(1)) delete n.mesh;
      const text = new TextEncoder().encode(JSON.stringify(json));
      const padded = new Uint8Array(Math.ceil(text.length / 4) * 4).fill(0x20);
      padded.set(text);
      const rest = glb.subarray(20 + jsonLength);
      const out = new Uint8Array(20 + padded.length + rest.length);
      out.set(glb.subarray(0, 20));
      out.set(padded, 20);
      out.set(rest, 20 + padded.length);
      const view = new DataView(out.buffer);
      view.setUint32(8, out.length, true);
      view.setUint32(12, padded.length, true);
      return out;
    };
    const post = self.postMessage.bind(self);
    self.postMessage = (msg, transfer) =>
      msg?.type === 'ready' ? post({ ...msg, glb: trim(msg.glb) }) : post(msg, transfer);
  })();\n`;
  await page.addInitScript((prelude) => {
    const real = URL.createObjectURL.bind(URL);
    URL.createObjectURL = (object: Blob | MediaSource) =>
      real(
        object instanceof Blob && /javascript/.test(object.type)
          ? new Blob([prelude, object], { type: object.type })
          : object,
      );
  }, prelude);
}

/** The status pill and the toasts lie over the view and change on their own. */
const VIEW_ONLY = { style: '#status, #toast-region { visibility: hidden !important; }' };

/** The 3D view once two captures in a row agree (the camera has settled). */
async function settledShot(page: Page): Promise<Buffer> {
  const canvas = page.locator('#viewport canvas').first();
  let last = await canvas.screenshot(VIEW_ONLY);
  for (let i = 0; i < 20; i++) {
    await page.waitForTimeout(250);
    const next = await canvas.screenshot(VIEW_ONLY);
    if (next.equals(last)) return next;
    last = next;
  }
  return last;
}

/** Frames the whole model (the F key, which a focused checkbox would keep). */
async function fitAll(page: Page): Promise<void> {
  await page.evaluate(() => (document.activeElement as HTMLElement | null)?.blur());
  await page.keyboard.press('f');
}

test('rooms are hidden at first and the IfcSpace category draws them', async ({ page }) => {
  test.skip(!fs.existsSync(TINY), 'the tiny rooms model is not staged');
  test.setTimeout(600_000);
  await openModel(page, TINY);
  const spaces = page.locator('#categories .category-toggle', { hasText: 'IfcSpace' }).locator('input');
  await expect(spaces).toHaveCount(1);
  await expect(spaces).not.toBeChecked();

  const without = await settledShot(page);
  await spaces.check();
  const withRooms = await settledShot(page);
  expect(withRooms.equals(without)).toBe(false);
  await spaces.uncheck();
  const again = await settledShot(page);
  expect(again.equals(without)).toBe(true);
});

test('a model with more spaces than other elements opens with them shown and framed', async ({ page }) => {
  test.skip(!fs.existsSync(TINY), 'the tiny rooms model is not staged');
  test.setTimeout(600_000);
  await keepOneContextMesh(page);
  await openModel(page, TINY);
  const spaces = page.locator('#categories .category-toggle', { hasText: 'IfcSpace' }).locator('input');
  await expect(spaces).toHaveCount(1);
  await expect(spaces).toBeChecked();

  const opened = await settledShot(page);
  await spaces.uncheck();
  const contextOnly = await settledShot(page);
  expect(contextOnly.equals(opened), 'the spaces were drawn').toBe(false);
  // Fitting the context alone moves the camera, so the opening view was not
  // framed on it; fitting with the spaces shown gives the opening view back.
  await fitAll(page);
  expect((await settledShot(page)).equals(contextOnly), 'the context alone frames differently').toBe(false);
  await spaces.check();
  await fitAll(page);
  expect((await settledShot(page)).equals(opened), 'the spaces were framed').toBe(true);
});

test('the IfcSpace checkbox keeps a change made while the meshes are loading', async ({ page }) => {
  test.skip(!fs.existsSync(TINY), 'the tiny rooms model is not staged');
  test.setTimeout(600_000);
  await keepOneContextMesh(page);
  // The page reads the GLB from a blob URL; hold that read until the test lets it go.
  await page.addInitScript(() => {
    const held = new Promise<void>((release) => {
      (window as unknown as { __releaseMeshes: () => void }).__releaseMeshes = release;
    });
    const real = window.fetch.bind(window);
    window.fetch = async (input, init) => {
      const url = input instanceof Request ? input.url : String(input);
      if (url.startsWith('blob:')) await held;
      return real(input, init);
    };
  });
  await openModel(page, TINY);
  const spaces = page.locator('#categories .category-toggle', { hasText: 'IfcSpace' }).locator('input');
  // The schedule offers to highlight a type only once its meshes are there.
  const highlight = page.getByRole('button', { name: /highlight/i });
  await expect(highlight).toHaveCount(0);
  await spaces.uncheck();
  await page.evaluate(() => (window as unknown as { __releaseMeshes: () => void }).__releaseMeshes());
  await expect(highlight).not.toHaveCount(0);
  await expect(spaces).not.toBeChecked();
});
