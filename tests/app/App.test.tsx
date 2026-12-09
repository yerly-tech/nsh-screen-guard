import { expect, open, test } from "nsh/test";
import { supported } from "nsh-screen-guard";

test("guards nest, release on unmount, and follow captured", async () => {
  const app = await open("./App.tsx", { clock: {} });
  expect(supported()).toBe(true);
  expect(await app.fake("nsh-screen-guard", "count")).toBe(3);
  expect(app.shows("text:not captured")).toBe(true);

  // The fake starts a recording; the hook polls it on the app clock.
  await app.fake("nsh-screen-guard", "captured", [true]);
  await app.clock!.runFor(300);
  expect(app.shows("text:captured")).toBe(true);
  expect(app.shows("text:captures: 1")).toBe(true);

  // Hiding the secret releases its two guards; the top hook still holds one.
  await app.press("Hide secret");
  expect(await app.fake("nsh-screen-guard", "count")).toBe(1);
  expect(app.shows("text:secret")).toBe(false);

  // A wrapper around another subtree guards while it is mounted.
  await app.press("Add nested");
  expect(await app.fake("nsh-screen-guard", "count")).toBe(2);
  await app.press("Remove nested");
  expect(await app.fake("nsh-screen-guard", "count")).toBe(1);

  await app.press("Show secret");
  expect(await app.fake("nsh-screen-guard", "count")).toBe(3);

  // Recording stops: the signal follows, and onCapture does not fire again.
  await app.fake("nsh-screen-guard", "captured", [false]);
  await app.clock!.runFor(300);
  expect(app.shows("text:not captured")).toBe(true);
  expect(app.shows("text:captures: 1")).toBe(true);
});
