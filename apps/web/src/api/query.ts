import { QueryClient } from "@tanstack/react-query";
import { ApiError } from "@web/api/client";

function shouldRetry(failures: number, error: unknown): boolean {
  if (error instanceof ApiError && error.status >= 400 && error.status < 500) return false;
  return failures < 2;
}

/** Holds only guidance, which is the same for everyone. A report never goes in here. */
export const queryClient = new QueryClient({
  defaultOptions: {
    queries: { retry: shouldRetry, staleTime: Number.POSITIVE_INFINITY },
  },
});
