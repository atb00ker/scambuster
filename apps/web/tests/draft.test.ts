import { expect, test } from "@rstest/core";
import { emptyDraft, localTime, OTHER_BANK, reportRequest } from "@web/report/draft";

test("local time is written as a datetime-local input holds it", () => {
  expect(localTime(new Date(2026, 11, 22, 15, 5))).toBe("2026-12-22T15:05");
});

test("a report names the listed bank, or the one the person typed", async () => {
  const draft = { ...emptyDraft(), link: "a.example", otherBank: "Example Bank" };
  expect((await reportRequest({ ...draft, bank: "sbi" }, "sms")).bank).toBe("sbi");
  expect((await reportRequest({ ...draft, bank: OTHER_BANK }, "sms")).bank).toBe("Example Bank");
});
