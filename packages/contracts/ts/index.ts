// Zod schemas for the API contracts. The Rust structs in `packages/contracts/src/` are the source
// of truth: `make contracts` regenerates the types in `ts/generated/`, and each schema below must
// satisfy its generated type, so drift fails `pnpm type-check`.

import type { BankDto } from "@contracts/generated/BankDto";
import type { DemonstrationDto } from "@contracts/generated/DemonstrationDto";
import type { ErrorResponse } from "@contracts/generated/ErrorResponse";
import type { GuidanceDto } from "@contracts/generated/GuidanceDto";
import type { HealthResponse } from "@contracts/generated/HealthResponse";
import type { ReportDto } from "@contracts/generated/ReportDto";
import type { ReportRequest } from "@contracts/generated/ReportRequest";
import type { RootResponse } from "@contracts/generated/RootResponse";
import { z } from "zod";

export type { ArrivalDto } from "@contracts/generated/ArrivalDto";
export type { BankDto } from "@contracts/generated/BankDto";
export type { ChannelDto } from "@contracts/generated/ChannelDto";
export type { ChannelKindDto } from "@contracts/generated/ChannelKindDto";
export type { ClueDto } from "@contracts/generated/ClueDto";
export type { ClueKindDto } from "@contracts/generated/ClueKindDto";
export type { DemonstrationDto } from "@contracts/generated/DemonstrationDto";
export type { DetailsResponse } from "@contracts/generated/DetailsResponse";
export type { ErrorResponse } from "@contracts/generated/ErrorResponse";
export type { ExportFormat } from "@contracts/generated/ExportFormat";
export type { ExportRequest } from "@contracts/generated/ExportRequest";
export type { GuidanceDto } from "@contracts/generated/GuidanceDto";
export type { GuideDto } from "@contracts/generated/GuideDto";
export type { HealthResponse } from "@contracts/generated/HealthResponse";
export type { HiddenAreaDto } from "@contracts/generated/HiddenAreaDto";
export type { ListResponse } from "@contracts/generated/ListResponse";
export type { MeaningDto } from "@contracts/generated/MeaningDto";
export type { ObservationDto } from "@contracts/generated/ObservationDto";
export type { ReportDto } from "@contracts/generated/ReportDto";
export type { ReportRequest } from "@contracts/generated/ReportRequest";
export type { RootResponse } from "@contracts/generated/RootResponse";
export type { ScreenshotDto } from "@contracts/generated/ScreenshotDto";
export type { ScreenshotRequest } from "@contracts/generated/ScreenshotRequest";
export type { SituationDto } from "@contracts/generated/SituationDto";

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
  kind: z.enum(["bank", "police", "government", "hosting"]),
  name: z.string(),
  purpose: z.string(),
  phone: z.string().nullable(),
  email: z.string().nullable(),
  website: z.string().nullable(),
  source: z.string().nullable(),
});

export const bankSchema = z.object({
  id: z.string(),
  name: z.string(),
  website: z.string(),
  phishingEmail: z.string(),
  fraudPhone: z.string().nullable(),
  source: z.string(),
  checkedOn: z.string(),
}) satisfies z.ZodType<BankDto>;

export const guidanceSchema = z.object({
  guides: z.array(
    z.object({
      situation: z.enum([
        "receivedOnly",
        "openedLink",
        "enteredDetails",
        "installedApp",
        "lostMoney",
      ]),
      title: z.string(),
      urgent: z.boolean(),
      steps: z.array(z.string()),
    })
  ),
  channels: z.array(channelSchema),
  meanings: z.array(z.object({ term: z.string(), text: z.string() })),
  checkedOn: z.string(),
}) satisfies z.ZodType<GuidanceDto>;

export const reportRequestSchema = z.object({
  link: z.string(),
  bank: z.string(),
  receivedAt: z.string(),
  arrival: z.enum([
    "sms",
    "whatsApp",
    "email",
    "phoneCall",
    "socialMedia",
    "searchResult",
    "other",
  ]),
  sender: z.string().optional(),
  observations: z
    .array(
      z.enum([
        "looksLikeBank",
        "asksPassword",
        "asksCode",
        "asksCard",
        "asksIdentity",
        "asksApp",
        "threatensBlock",
        "promisesReward",
      ])
    )
    .optional(),
  description: z.string().optional(),
  suspicion: z.string().optional(),
  keepLinkDetails: z.boolean().optional(),
  screenshot: z
    .object({
      data: z.string(),
      hiddenAreas: z
        .array(
          z.object({
            left: z.number(),
            top: z.number(),
            width: z.number(),
            height: z.number(),
          })
        )
        .optional(),
    })
    .optional(),
}) satisfies z.ZodType<ReportRequest>;

export const demonstrationSchema = z.object({
  id: z.string(),
  title: z.string(),
  message: z.string(),
  lessons: z.array(z.string()),
  report: reportRequestSchema,
}) satisfies z.ZodType<DemonstrationDto>;

export const reportSchema = z.object({
  subject: z.string(),
  text: z.string(),
  address: z.string(),
  clues: z.array(
    z.object({
      kind: z.enum([
        "officialAddress",
        "otherBankAddress",
        "outsideBankZone",
        "borrowedName",
        "hiddenHost",
        "numericHost",
        "lookalikeLetters",
        "shortAddress",
        "appDownload",
        "notEncrypted",
      ]),
      text: z.string(),
    })
  ),
  removed: z.array(z.string()),
  screenshot: z
    .object({
      mediaType: z.string(),
      data: z.string(),
      width: z.number(),
      height: z.number(),
    })
    .nullable(),
  channels: z.array(channelSchema),
}) satisfies z.ZodType<ReportDto>;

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
