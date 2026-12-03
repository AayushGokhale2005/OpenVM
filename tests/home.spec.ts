import { test, expect } from "@playwright/test";
test("configuration is accessible, responsive, and loads no VM assets before launch", async ({
  page,
}) => {
  const requests: string[] = [];
  page.on("request", (r) => {
    if (r.url().includes("/vm/")) requests.push(r.url());
  });
  await page.goto("/");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "An operating system.Inside your browser.",
  );
  await page.getByRole("button", { name: "512 MB" }).click();
  await expect(page.getByRole("button", { name: "512 MB" })).toHaveAttribute(
    "aria-pressed",
    "true",
  );
  await page.getByRole("button", { name: "Switch to light mode" }).click();
  await expect(page.locator("html")).toHaveAttribute("data-theme", "light");
  await page
    .getByRole("button", { name: "Documentation", exact: true })
    .click();
  await expect(
    page.getByRole("heading", { name: "Getting started" }),
  ).toBeVisible();
  await page.getByRole("button", { name: "Close documentation" }).click();
  await page.setViewportSize({ width: 390, height: 844 });
  expect(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= innerWidth,
    ),
  ).toBe(true);
  expect(requests).toEqual([]);
});
