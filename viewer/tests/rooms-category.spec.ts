import { expect, test, type Page } from '@playwright/test';
import fs from 'node:fs';
import path from 'node:path';

// Rooms are in the GLB but out of its default scene, as Revit's 3D views
// leave them out. The viewer adds them to the model and the IfcSpace category
// shows or hides them: hidden at first in a model that draws other elements.
// Ticking the category must draw them, and unticking must give back the same
// picture. On the tiny rooms model (MIT, the gallery's), staged in public/demos.

const TINY = path.join(process.cwd(), 'public/demos/tiny-2023-4-rooms.rvt');

async function openModel(page: Page, file: string): Promise<void> {
  await page.goto('/');
  await expect(page.locator('#status')).toHaveText(/Ready/);
  await page.locator('#file-input').setInputFiles(file);
  await expect(page.locator('#status')).toHaveText(/Loaded/, { timeout: 600_000 });
}

/** The 3D view once two captures in a row agree (the camera has settled). */
async function settledShot(page: Page): Promise<Buffer> {
  const canvas = page.locator('#viewport canvas').first();
  let last = await canvas.screenshot();
  for (let i = 0; i < 20; i++) {
    await page.waitForTimeout(250);
    const next = await canvas.screenshot();
    if (next.equals(last)) return next;
    last = next;
  }
  return last;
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
