import { errorResponseSchema, REQUEST_ID_HEADER } from "@scambuster/contracts";
import { API_URL } from "@web/config";
import { log } from "@web/logging";

type ResponseSchema<T> = {
  parse: (body: unknown) => T;
};

type RequestOptions = {
  /** Sent as JSON with `POST`. Without it the request is a `GET`. */
  body?: unknown;
};

/** A failed request. `status` is 0 when the server could not be reached. */
export class ApiError extends Error {
  constructor(
    message: string,
    readonly status: number,
    readonly field?: string,
    readonly code?: string,
    readonly requestId?: string
  ) {
    super(message);
    this.name = "ApiError";
  }
}

async function readError(response: Response): Promise<ApiError> {
  const requestId = response.headers.get(REQUEST_ID_HEADER) ?? undefined;
  const parsed = errorResponseSchema.safeParse(await response.json().catch(() => undefined));
  const message = parsed.success
    ? parsed.data.error
    : `The server answered with status ${response.status}.`;
  return new ApiError(message, response.status, parsed.data?.field, parsed.data?.code, requestId);
}

/** Sends a request and returns the answer when it is a success. Throws `ApiError` otherwise. */
async function apiRequest(path: string, { body }: RequestOptions): Promise<Response> {
  const init: RequestInit =
    body === undefined
      ? {}
      : {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(body),
        };

  let response: Response;
  try {
    response = await fetch(`${API_URL}${path}`, init);
  } catch {
    log("warn", "web.api.request.unreachable", { path });
    throw new ApiError("Scambuster cannot be reached. Check your connection and try again.", 0);
  }
  if (response.ok) return response;

  const error = await readError(response);
  // Never the message or the request: both can hold what a person typed.
  log("warn", "web.api.request.failed", {
    path,
    status: error.status,
    code: error.code,
    field: error.field,
    requestId: error.requestId,
  });
  throw error;
}

export async function apiFetch<T>(
  path: string,
  schema: ResponseSchema<T>,
  options: RequestOptions = {}
): Promise<T> {
  const response = await apiRequest(path, options);
  return schema.parse(await response.json());
}
