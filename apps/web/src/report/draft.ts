import type { ArrivalDto, HiddenAreaDto, ReportRequest } from "@scambuster/contracts";

export type Picture = {
  file: File;
  /** An object URL of `file`. */
  url: string;
  hiddenAreas: HiddenAreaDto[];
};

/** What the person filled in so far. It lives in memory only and is gone after a reload. */
export type Draft = {
  link: string;
  /** The id of a listed bank, `OTHER_BANK`, or empty. */
  bank: string;
  /** The name the person typed for a bank that is not listed. */
  otherBank: string;
  arrival: ArrivalDto | "";
  /** The time in the person's own zone, as a `datetime-local` input holds it. */
  receivedAt: string;
  note: string;
  picture: Picture | null;
};

export const OTHER_BANK = "other";

export const ARRIVAL_LABELS: Record<ArrivalDto, string> = {
  sms: "SMS",
  whatsApp: "WhatsApp",
  email: "Email",
  phoneCall: "Phone Call",
  socialMedia: "Social Media",
  searchResult: "Search Or Ad",
  other: "Another Way",
};

/** `date` as a `datetime-local` input holds it, in the person's own zone. */
export function localTime(date: Date): string {
  const two = (value: number) => String(value).padStart(2, "0");
  const day = `${date.getFullYear()}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
  return `${day}T${two(date.getHours())}:${two(date.getMinutes())}`;
}

/** An empty form, with the time set to now. */
export function emptyDraft(): Draft {
  return {
    link: "",
    bank: "",
    otherBank: "",
    arrival: "",
    receivedAt: localTime(new Date()),
    note: "",
    picture: null,
  };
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

export async function reportRequest(draft: Draft, arrival: ArrivalDto): Promise<ReportRequest> {
  const { picture } = draft;
  return {
    link: draft.link,
    bank: draft.bank === OTHER_BANK ? draft.otherBank : draft.bank,
    receivedAt: new Date(draft.receivedAt).toISOString(),
    arrival,
    note: draft.note,
    ...(picture && {
      screenshot: { data: await base64(picture.file), hiddenAreas: picture.hiddenAreas },
    }),
  };
}
