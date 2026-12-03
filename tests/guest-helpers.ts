import { expect, type Page } from "@playwright/test";
export async function instrument(page: Page) {
  await page.addInitScript(() => {
    let constructor: any;
    Object.defineProperty(window, "V86", {
      configurable: true,
      get: () => constructor,
      set: (value) => {
        constructor = function (options: any) {
          const vm = new value(options);
          (window as any).__vm = vm;
          (window as any).__serial = "";
          vm.add_listener(
            "serial0-output-byte",
            (b: number) => ((window as any).__serial += String.fromCharCode(b)),
          );
          return vm;
        };
      },
    });
  });
}
export async function desktop(page: Page) {
  // Assert real DSL wallpaper pixels, not merely emulator initialization or a video mode event.
  await expect
    .poll(
      () =>
        page.evaluate(() => {
          const canvas = document.querySelector("canvas");
          if (canvas?.width !== 1024) return false;
          const data = canvas
            .getContext("2d")!
            .getImageData(650, 580, 1, 1).data;
          return data[0] > 200 && data[1] > 200 && data[2] > 200;
        }),
      { timeout: 100000, intervals: [1000] },
    )
    .toBe(true);
}
export async function typeGuest(page: Page, text: string) {
  const shifted: Record<string, string> = {
    ">": ".",
    "<": ",",
    ":": ";",
    '"': "'",
    _: "-",
    "|": "\\",
    "&": "7",
    "!": "1",
    "(": "9",
    ")": "0",
    "+": "=",
    "?": "/",
    "*": "8",
    $: "4",
  };
  for (const char of text) {
    if (char === "\n") {
      await page.keyboard.press("Enter", { delay: 80 });
      continue;
    }
    if (/[A-Z]/.test(char) || shifted[char])
      await page.keyboard.press(
        "Shift+" + (shifted[char] || char.toLowerCase()),
        { delay: 80 },
      );
    else
      await page.keyboard.press(char === " " ? "Space" : char, { delay: 80 });
  }
}
export async function terminal(page: Page) {
  await page.waitForTimeout(1500);
  await page.locator("canvas").click();
  const rect = (await page.locator("canvas").boundingBox())!;
  await page.evaluate(() => (window as any).__vm.mouse_set_enabled(false));
  await page.mouse.move(rect.x + rect.width - 2, rect.y + rect.height - 2);
  await page.evaluate(() => (window as any).__vm.mouse_set_enabled(true));
  await page.mouse.move(rect.x + 2, rect.y + 2, { steps: 80 });
  await page.mouse.move(rect.x + 32, rect.y + 32, { steps: 15 });
  await page.mouse.dblclick(rect.x + 32, rect.y + 32, { delay: 90 });
  await page.waitForTimeout(1500);
  await page.mouse.move(rect.x + 160, rect.y + 150, { steps: 30 });
  await page.mouse.click(rect.x + 160, rect.y + 150, { delay: 120 });
  await page.waitForTimeout(300);
}
