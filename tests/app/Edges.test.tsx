import { expect, open, test } from "nsh/test";

test("onCapture fires on each recording, and unmounting every guard leaves 0", async () => {
  const app = await open("./Edges.tsx", { clock: {} });
  expect(await app.fake("nsh-screen-guard", "count")).toBe(2);
  expect(app.shows("text:captures: 0")).toBe(true);

  // The first recording fires onCapture.
  await app.fake("nsh-screen-guard", "captured", [true]);
  await app.clock!.runFor(300);
  expect(app.shows("text:captures: 1")).toBe(true);

  // Stopping does not fire it again.
  await app.fake("nsh-screen-guard", "captured", [false]);
  await app.clock!.runFor(300);
  expect(app.shows("text:captures: 1")).toBe(true);

  // A second recording fires it again.
  await app.fake("nsh-screen-guard", "captured", [true]);
  await app.clock!.runFor(300);
  expect(app.shows("text:captures: 2")).toBe(true);

  // Every guarded component unmounts while captured; nothing is left.
  await app.press("Unmount guarded");
  expect(await app.fake("nsh-screen-guard", "count")).toBe(0);
});
