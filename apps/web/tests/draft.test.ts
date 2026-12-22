import { expect, test } from "@rstest/core";
import type { DemonstrationDto } from "@scambuster/contracts";
import {
  EMPTY_DRAFT,
  exampleDraft,
  fieldStep,
  hasContent,
  isReady,
  localTime,
} from "@web/report/draft";
import path from "@web/routes/path";

test("an empty draft has no content and is not ready", () => {
  expect(hasContent(EMPTY_DRAFT)).toBe(false);
  expect(isReady(EMPTY_DRAFT)).toBe(false);
});

test("a draft is ready only with a link, bank, time and arrival", () => {
  const draft = { ...EMPTY_DRAFT, link: "a.example", bank: "sbi", receivedAt: "2026-12-22T15:00" };
  expect(isReady(draft)).toBe(false);
  expect(isReady({ ...draft, arrival: "sms" })).toBe(true);
});

test("the example flag alone is not content to warn about", () => {
  expect(hasContent({ ...EMPTY_DRAFT, example: true })).toBe(false);
  expect(hasContent({ ...EMPTY_DRAFT, link: "a.example" })).toBe(true);
});

test("a refused field points at the step that holds it", () => {
  expect(fieldStep("link")).toBe(path.report);
  expect(fieldStep("arrival")).toBe(path.report);
  expect(fieldStep("description")).toBe(path.reportDetails);
  expect(fieldStep("screenshot")).toBe(path.reportScreenshot);
});

test("an example fills the draft and marks it as practice", () => {
  const example: DemonstrationDto = {
    id: "x",
    title: "t",
    message: "m",
    lessons: ["l"],
    report: {
      link: "https://examplebank.example/",
      bank: "Example Bank",
      receivedAt: "2026-12-22T09:30:00Z",
      arrival: "sms",
      observations: ["asksCode"],
    },
  };
  const draft = exampleDraft(example);
  expect(draft.example).toBe(true);
  expect(draft.link).toBe("https://examplebank.example/");
  expect(draft.observations).toEqual(["asksCode"]);
  expect(isReady(draft)).toBe(true);
});

test("local time round-trips through a datetime-local string", () => {
  const text = localTime(new Date(2026, 11, 22, 15, 5));
  expect(text).toBe("2026-12-22T15:05");
});
