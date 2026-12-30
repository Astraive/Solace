/** Test-only irreversible claim; operation may throw and is not retried. */
export function releaseOnce<T>(attempt: {releaseStarted: boolean}, operation: () => T): T;
