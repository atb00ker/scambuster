import { expect, test } from "@rstest/core";
import { emailAddress } from "@web/report/email";

test("without a report it is a plain mailto", () => {
  expect(emailAddress("abuse@bank.example")).toBe("mailto:abuse@bank.example");
});

test("a short report goes into the body", () => {
  const address = emailAddress("abuse@bank.example", { subject: "Report", text: "line one" });
  expect(address).toContain("subject=Report");
  expect(address).toContain("body=line%20one");
});

test("a report too long for an address keeps only the subject", () => {
  const address = emailAddress("abuse@bank.example", { subject: "Report", text: "x".repeat(4000) });
  expect(address).toBe("mailto:abuse@bank.example?subject=Report");
  expect(address).not.toContain("body=");
});
