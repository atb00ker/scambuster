import {
  detailsResponseSchema,
  type ExportFormat,
  type ExportRequest,
  type ReportDto,
  type ReportRequest,
  reportSchema,
} from "@scambuster/contracts";
import { apiFetch, apiRequest } from "@web/api/client";
import API from "@web/api/endpoints";

const previewResponse = detailsResponseSchema(reportSchema);

export async function previewReport(
  report: ReportRequest,
  signal: AbortSignal
): Promise<ReportDto> {
  return (await apiFetch(API.preview, previewResponse, { body: report, signal })).data;
}

/** The report as a file. Call it only after the person has read the preview. */
export async function exportReport(report: ReportRequest, format: ExportFormat): Promise<Blob> {
  const body: ExportRequest = { report, format, reviewed: true };
  return (await apiRequest(API.export, { body })).blob();
}
