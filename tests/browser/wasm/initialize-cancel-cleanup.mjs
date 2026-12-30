// Test-only ownership helper, not a production/native operation.
// Claim cleanup before any call that could fail after releasing resources.
/** @template T @param {{releaseStarted:boolean}} attempt @param {()=>T} operation @returns {T} */
export function releaseOnce(attempt, operation) {
  if (attempt.releaseStarted) throw Error("cancel-fixture:cleanup-already-started");
  attempt.releaseStarted = true;
  return operation();
}
