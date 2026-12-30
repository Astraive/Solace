import { expect, test } from "bun:test";
import { releaseOnce } from "./initialize-cancel-cleanup.mjs";

test("test-only cleanup claim is irreversible even if a controlled caller callback throws", () => {
  const attempt = {releaseStarted: false};
  const failure = Error("synthetic caller control, not a native failure");
  let calls = 0;
  expect(() => releaseOnce(attempt, () => {
    expect(attempt.releaseStarted).toBe(true);
    calls++;
    throw failure;
  })).toThrow(failure);
  expect(attempt.releaseStarted).toBe(true);
  expect(() => releaseOnce(attempt, () => { calls++; })).toThrow("cleanup-already-started");
  expect(calls).toBe(1);
});
