import { test, expect } from "@playwright/test";
import { desktop, instrument, terminal, typeGuest } from "./guest-helpers";
test("real Linux: shell, file editing, pause, fullscreen, clean restart and shutdown", async ({
  page,
}) => {
  test.setTimeout(300000);
  const errors: string[] = [];
  page.on("pageerror", (e) => errors.push(e.message));
  await instrument(page);
  await page.goto("/");
  await page.getByRole("button", { name: "Launch Linux", exact: true }).click();
  await desktop(page);
  await terminal(page);
  await typeGuest(page, "echo openvm-proof > /dev/ttyS0\n");
  await expect
    .poll(() => page.evaluate(() => (window as any).__serial))
    .toContain("openvm-proof");
  await typeGuest(page, "vi /home/dsl/openvm.txt\n");
  await page.waitForTimeout(500);
  await page.keyboard.type("iedited in linux", { delay: 70 });
  await page.keyboard.press("Escape", { delay: 100 });
  await typeGuest(page, ":wq\ncat /home/dsl/openvm.txt > /dev/ttyS0\n");
  await expect
    .poll(() => page.evaluate(() => (window as any).__serial))
    .toContain("edited in linux");
  await typeGuest(
    page,
    "uname -s > /dev/ttyS0\nwget -q -O /tmp/openvm-web http://example.com/; grep 'Example Domain' /tmp/openvm-web > /dev/ttyS0\nemelfm &\n",
  );
  await expect
    .poll(() => page.evaluate(() => (window as any).__serial), {
      timeout: 20000,
    })
    .toContain("Example Domain");
  await expect
    .poll(() => page.evaluate(() => (window as any).__serial))
    .toContain("Linux");
  await page.waitForTimeout(600);
  await page.screenshot({ path: "test-results/linux-files.png" });
  await page.getByRole("button", { name: "Pause", exact: true }).click();
  await expect
    .poll(() => page.evaluate(() => (window as any).__vm.is_running()))
    .toBe(false);
  const counter = await page.evaluate(() =>
    (window as any).__vm.get_instruction_counter(),
  );
  await page.waitForTimeout(200);
  expect(
    await page.evaluate(() => (window as any).__vm.get_instruction_counter()),
  ).toBe(counter);
  await page.getByLabel("Resume", { exact: true }).click();
  await expect
    .poll(() => page.evaluate(() => (window as any).__vm.is_running()))
    .toBe(true);
  await page.getByRole("button", { name: "Fullscreen", exact: true }).click();
  await expect
    .poll(() => page.evaluate(() => !!document.fullscreenElement))
    .toBe(true);
  await page.getByRole("button", { name: "Fullscreen", exact: true }).click();
  await page
    .getByRole("button", { name: "Native resolution", exact: true })
    .click();
  let box = (await page.locator("canvas").boundingBox())!;
  expect(box.width).toBe(1024);
  expect(box.height).toBe(768);
  await page
    .getByRole("button", { name: "Fit to viewport", exact: true })
    .click();
  await page.setViewportSize({ width: 1100, height: 800 });
  box = (await page.locator("canvas").boundingBox())!;
  expect(box.width / box.height).toBeCloseTo(4 / 3, 2);
  await page.setViewportSize({ width: 1440, height: 1000 });
  await page.evaluate(() => {
    (window as any).__previousVM = (window as any).__vm;
  });
  await page.getByRole("button", { name: "Restart", exact: true }).click();
  await expect
    .poll(() =>
      page.evaluate(
        () => (window as any).__vm !== (window as any).__previousVM,
      ),
    )
    .toBe(true);
  await desktop(page);
  await terminal(page);
  await typeGuest(
    page,
    "if test -f /home/dsl/openvm.txt; then echo dirty; else echo clean; fi > /dev/ttyS0\n",
  );
  await expect
    .poll(() => page.evaluate(() => (window as any).__serial))
    .toContain("clean");
  expect(await page.evaluate(() => (window as any).__serial)).not.toContain(
    "dirty",
  );
  await page.getByRole("button", { name: "Shutdown", exact: true }).click();
  await expect(page.getByRole("heading", { level: 1 })).toBeVisible();
  // A separately launched VM also starts from the original read-only ISO.
  await page.getByRole("button", { name: "Launch Linux", exact: true }).click();
  await desktop(page);
  await terminal(page);
  await typeGuest(
    page,
    "if test -f /home/dsl/openvm.txt; then echo dirty; else echo clean; fi > /dev/ttyS0\n",
  );
  await expect
    .poll(() => page.evaluate(() => (window as any).__serial))
    .toContain("clean");
  await page.getByRole("button", { name: "Shutdown", exact: true }).click();
  expect(errors).toEqual([]);
});
