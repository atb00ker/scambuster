import type {
  ArrivalDto,
  BankDto,
  DemonstrationDto,
  HiddenAreaDto,
  ObservationDto,
  ReportRequest,
} from "@scambuster/contracts";
import path from "@web/routes/path";

export type Picture = {
  file: File;
  /** An object URL of `file`. */
  url: string;
  hiddenAreas: HiddenAreaDto[];
};

/** What the person filled in so far. It lives in memory only and is gone after a reload. */
export type Draft = {
  link: string;
  /** The id of a listed bank, or a name the person typed. */
  bank: string;
  /** The time in the person's own zone, as a `datetime-local` input holds it. */
  receivedAt: string;
  arrival: ArrivalDto | null;
  sender: string;
  observations: ObservationDto[];
  description: string;
  suspicion: string;
  keepLinkDetails: boolean;
  picture: Picture | null;
  /** Filled from a fictional example, so it must not be sent to anyone. */
  example: boolean;
};

export const EMPTY_DRAFT: Draft = {
  link: "",
  bank: "",
  receivedAt: "",
  arrival: null,
  sender: "",
  observations: [],
  description: "",
  suspicion: "",
  keepLinkDetails: false,
  picture: null,
  example: false,
};

export const ARRIVAL_LABELS: Record<ArrivalDto, string> = {
  sms: "SMS",
  whatsApp: "WhatsApp",
  email: "Email",
  phoneCall: "Phone Call",
  socialMedia: "Social Media",
  searchResult: "Search or Ad",
  other: "Another Way",
};

export const OBSERVATION_LABELS: Record<ObservationDto, string> = {
  looksLikeBank: "It used the bank's name, logo or design",
  asksPassword: "It asked for a net banking user name or password",
  asksCode: "It asked for an OTP, PIN or CVV",
  asksCard: "It asked for a card number",
  asksIdentity: "It asked for Aadhaar, PAN or KYC details",
  asksApp: "It asked me to install an app",
  threatensBlock: "It said my account or card would be blocked",
  promisesReward: "It promised a reward, refund or points",
};

/** `date` as a `datetime-local` input holds it, in the person's own zone. */
export function localTime(date: Date): string {
  const two = (value: number) => String(value).padStart(2, "0");
  const day = `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
  return `${day}T${two(date.getHours())}:${two(date.getMinutes())}`;
}

export function hasContent(draft: Draft): boolean {
  return Object.entries(draft).some(
    ([name, value]) => name !== "example" && (Array.isArray(value) ? value.length > 0 : value)
  );
}

export function exampleDraft({ report }: DemonstrationDto): Draft {
  return {
    ...EMPTY_DRAFT,
    link: report.link,
    bank: report.bank,
    receivedAt: localTime(new Date(report.receivedAt)),
    arrival: report.arrival,
    sender: report.sender ?? "",
    observations: report.observations ?? [],
    description: report.description ?? "",
    suspicion: report.suspicion ?? "",
    example: true,
  };
}

/** `true` once the first step holds everything a report needs. */
export function isReady(draft: Draft): draft is Draft & { arrival: ArrivalDto } {
  return Boolean(draft.link.trim() && draft.bank.trim() && draft.receivedAt && draft.arrival);
}

export function isListed(bank: string, banks: BankDto[]): boolean {
  return banks.some(({ id }) => id === bank);
}

async function base64(file: File): Promise<string> {
  const reader = new FileReader();
  const address = await new Promise<string>((resolve, reject) => {
    reader.onload = () => resolve(String(reader.result));
    reader.onerror = () => reject(reader.error);
    reader.readAsDataURL(file);
  });
  return address.slice(address.indexOf(",") + 1);
}

export async function reportRequest(
  draft: Draft & { arrival: ArrivalDto }
): Promise<ReportRequest> {
  const { picture } = draft;
  return {
    link: draft.link,
    bank: draft.bank,
    receivedAt: new Date(draft.receivedAt).toISOString(),
    arrival: draft.arrival,
    sender: draft.sender,
    observations: draft.observations,
    description: draft.description,
    suspicion: draft.suspicion,
    keepLinkDetails: draft.keepLinkDetails,
    ...(picture && {
      screenshot: { data: await base64(picture.file), hiddenAreas: picture.hiddenAreas },
    }),
  };
}

/** The step where a field the API refused can be corrected. */
export function fieldStep(field: string): string {
  if (field === "screenshot") return path.reportScreenshot;
  if (field === "description" || field === "suspicion") return path.reportDetails;
  return path.report;
}
