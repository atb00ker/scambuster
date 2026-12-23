import type { ArrivalDto } from "@scambuster/contracts";
import { ApiError } from "@web/api/client";
import { useGuidance } from "@web/api/routes/guidance";
import { submitReport } from "@web/api/routes/reports";
import Button from "@web/components/Button/Button";
import { Field, type Problem } from "@web/components/Form/Field";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { ScreenshotField } from "@web/components/Screenshot/ScreenshotField";
import {
  ARRIVAL_LABELS,
  type Draft,
  emptyDraft,
  OTHER_BANK,
  reportRequest,
} from "@web/report/draft";
import path from "@web/routes/path";
import { type Dispatch, type FC, type SetStateAction, useEffect, useState } from "react";
import { useNavigate } from "react-router-dom";

const ARRIVALS = Object.entries(ARRIVAL_LABELS) as [ArrivalDto, string][];
const FIELDS = ["link", "bank", "arrival", "receivedAt", "note", "screenshot"];

type ReportPageProps = {
  draft: Draft;
  onDraftChange: Dispatch<SetStateAction<Draft>>;
};

const ReportPage: FC<ReportPageProps> = ({ draft, onDraftChange }) => {
  const { data: guidance } = useGuidance();
  const navigate = useNavigate();
  const [sending, setSending] = useState(false);
  const [problem, setProblem] = useState<Problem | null>(null);

  useEffect(() => {
    if (problem) document.getElementById(problem.field)?.focus();
  }, [problem]);

  const change = (part: Partial<Draft>) => {
    onDraftChange((current) => ({ ...current, ...part }));
    setProblem(null);
  };

  const submit = async (arrival: ArrivalDto) => {
    setSending(true);
    setProblem(null);
    try {
      const submitted = await submitReport(await reportRequest(draft, arrival));
      if (draft.picture) URL.revokeObjectURL(draft.picture.url);
      onDraftChange(emptyDraft());
      navigate(path.help, { state: submitted });
    } catch (error) {
      const known = error instanceof ApiError;
      setProblem({
        field: known && error.field && FIELDS.includes(error.field) ? error.field : "",
        message: known ? error.message : "The report was not submitted. Try again.",
      });
      setSending(false);
    }
  };

  return (
    <form
      onSubmit={(event) => {
        event.preventDefault();
        if (draft.arrival && !sending) submit(draft.arrival);
      }}
    >
      <PageTitle />
      <h1 className="page-title">Report A Fake Bank Link</h1>
      <p className="mt-3 text-muted">Paste the link without opening it. We never open it.</p>

      <div className="mt-8 flex flex-col gap-5">
        <Field name="link" label="The Link" problem={problem}>
          {(control) => (
            <input
              {...control}
              className={`${control.className} font-mono`}
              inputMode="url"
              autoComplete="off"
              autoCapitalize="none"
              autoCorrect="off"
              spellCheck={false}
              value={draft.link}
              onChange={(event) => change({ link: event.target.value })}
            />
          )}
        </Field>

        <Field name="bankChoice" label="Which Bank Does It Pretend To Be?" problem={problem}>
          {(control) => (
            <select
              {...control}
              value={draft.bank}
              onChange={(event) => change({ bank: event.target.value })}
            >
              <option value="" disabled>
                Choose A Bank
              </option>
              {guidance?.banks.map(({ id, name }) => (
                <option key={id} value={id}>
                  {name}
                </option>
              ))}
              <option value={OTHER_BANK}>Another Bank</option>
            </select>
          )}
        </Field>

        {draft.bank === OTHER_BANK && (
          <Field name="bank" label="Name Of The Bank" problem={problem}>
            {(control) => (
              <input
                {...control}
                autoComplete="off"
                maxLength={120}
                value={draft.otherBank}
                onChange={(event) => change({ otherBank: event.target.value })}
              />
            )}
          </Field>
        )}

        <div className="grid gap-5 sm:grid-cols-2 sm:gap-4">
          <Field name="arrival" label="How Did You Get It?" problem={problem}>
            {(control) => (
              <select
                {...control}
                value={draft.arrival}
                onChange={(event) => change({ arrival: event.target.value as ArrivalDto })}
              >
                <option value="" disabled>
                  Choose One
                </option>
                {ARRIVALS.map(([arrival, label]) => (
                  <option key={arrival} value={arrival}>
                    {label}
                  </option>
                ))}
              </select>
            )}
          </Field>

          <Field name="receivedAt" label="When?" problem={problem}>
            {(control) => (
              <input
                {...control}
                type="datetime-local"
                value={draft.receivedAt}
                onChange={(event) => change({ receivedAt: event.target.value })}
              />
            )}
          </Field>
        </div>

        <Field name="note" label="Anything Else?" optional problem={problem}>
          {(control) => (
            <textarea
              {...control}
              rows={3}
              maxLength={4000}
              value={draft.note}
              onChange={(event) => change({ note: event.target.value })}
            />
          )}
        </Field>

        <ScreenshotField
          picture={draft.picture}
          problem={problem}
          onChange={(picture) => change({ picture })}
          onProblem={(message) => setProblem({ field: "screenshot", message })}
        />

        <div>
          {problem?.field === "" && (
            <p role="alert" className="field-error mb-3">
              {problem.message}
            </p>
          )}
          <Button type="submit" className="min-h-14 w-full" disabled={sending}>
            {sending ? "Submitting" : "Submit"}
          </Button>
        </div>
      </div>

      <div className="mt-8 flex flex-col gap-2 text-[0.9375rem] text-muted">
        <p>Never type a password, OTP or card number here.</p>
        <p>
          Your report is kept privately. Only the person who runs Scambuster can read it
          {guidance && `, and it is deleted after ${guidance.daysKept} days`}.
        </p>
      </div>
    </form>
  );
};

export default ReportPage;
