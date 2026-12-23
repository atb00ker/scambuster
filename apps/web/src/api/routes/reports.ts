import {
  detailsResponseSchema,
  type ReportRequest,
  type SubmittedDto,
  submittedSchema,
} from "@scambuster/contracts";
import { apiFetch } from "@web/api/client";
import API from "@web/api/endpoints";

const submittedResponse = detailsResponseSchema(submittedSchema);

/** Resolves only once the server has stored the report. */
export async function submitReport(report: ReportRequest): Promise<SubmittedDto> {
  return (await apiFetch(API.reports, submittedResponse, { body: report })).data;
}
