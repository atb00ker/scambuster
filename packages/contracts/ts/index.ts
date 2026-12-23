// Zod schemas for the API contracts. The Rust structs in `packages/contracts/src/` are the source
// of truth: `make contracts` regenerates the types in `ts/generated/`, and each schema below must
// satisfy its generated type, so drift fails `pnpm type-check`.

import type { ErrorResponse } from "@contracts/generated/ErrorResponse";
import type { GuidanceDto } from "@contracts/generated/GuidanceDto";
import type { HealthResponse } from "@contracts/generated/HealthResponse";
import type { RootResponse } from "@contracts/generated/RootResponse";
import type { SubmittedDto } from "@contracts/generated/SubmittedDto";
import { z } from "zod";

export type { ArrivalDto } from "@contracts/generated/ArrivalDto";
export type { BankDto } from "@contracts/generated/BankDto";
export type { ChannelDto } from "@contracts/generated/ChannelDto";
export type { ContactDto } from "@contracts/generated/ContactDto";
export type { DetailsResponse } from "@contracts/generated/DetailsResponse";
export type { ErrorResponse } from "@contracts/generated/ErrorResponse";
export type { GuidanceDto } from "@contracts/generated/GuidanceDto";
export type { GuideDto } from "@contracts/generated/GuideDto";
export type { HealthResponse } from "@contracts/generated/HealthResponse";
export type { HiddenAreaDto } from "@contracts/generated/HiddenAreaDto";
export type { ListResponse } from "@contracts/generated/ListResponse";
export type { ReportRequest } from "@contracts/generated/ReportRequest";
export type { RootResponse } from "@contracts/generated/RootResponse";
export type { ScreenshotRequest } from "@contracts/generated/ScreenshotRequest";
export type { SubmittedDto } from "@contracts/generated/SubmittedDto";

export const REQUEST_ID_HEADER = "X-Request-Id";

export const rootResponseSchema = z.object({
  status: z.string(),
}) satisfies z.ZodType<RootResponse>;

export const healthResponseSchema = z.object({
  status: z.string(),
}) satisfies z.ZodType<HealthResponse>;

export const errorResponseSchema = z.object({
  error: z.string(),
  code: z.string().optional(),
  field: z.string().optional(),
  details: z.record(z.string(), z.json()).optional(),
  requestId: z.string().optional(),
}) satisfies z.ZodType<ErrorResponse>;

const channelSchema = z.object({
  name: z.string(),
  purpose: z.string(),
  contact: z.object({ label: z.string(), href: z.string() }).nullable(),
});

export const guidanceSchema = z.object({
  banks: z.array(z.object({ id: z.string(), name: z.string() })),
  channels: z.array(channelSchema),
  guides: z.array(z.object({ title: z.string(), steps: z.array(z.string()) })),
  daysKept: z.number(),
}) satisfies z.ZodType<GuidanceDto>;

export const submittedSchema = z.object({
  channels: z.array(channelSchema),
}) satisfies z.ZodType<SubmittedDto>;

/** `{ items, total }` list envelope around `item`. */
export function listResponseSchema<T extends z.ZodType>(item: T) {
  return z.object({
    items: z.array(item),
    total: z.number().int().nonnegative(),
  });
}

/** `{ data }` details envelope around `data`. Pass `schema.nullable()` when absence is valid. */
export function detailsResponseSchema<T extends z.ZodType>(data: T) {
  return z.object({ data });
}
