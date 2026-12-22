import type { ArrivalDto, ExportFormat, ReportDto, ReportRequest } from "@scambuster/contracts";
import { ApiError } from "@web/api/client";
import { exportReport, previewReport } from "@web/api/routes/reports";
import Button, { ButtonLink } from "@web/components/Button/Button";
import { ChannelCard } from "@web/components/Channel/ChannelCard";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { LoadError } from "@web/components/Load/LoadError";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useDraft } from "@web/report/DraftContext";
import { type Draft, fieldStep, isReady, reportRequest } from "@web/report/draft";
import path from "@web/routes/path";
import { type FC, useEffect, useState } from "react";
import { LuCopy, LuDownload, LuEye, LuShieldCheck } from "react-icons/lu";
import { useNavigate } from "react-router-dom";

type Preview =
  | { state: "loading" }
  | { state: "failed"; message: string }
  | { state: "ready"; report: ReportDto; request: ReportRequest };

const FILE_NAMES: Record<ExportFormat, string> = {
  html: "phishing-report.html",
  text: "phishing-report.txt",
};

function save(file: Blob, name: string): void {
  const url = URL.createObjectURL(file);
  const link = document.createElement("a");
  link.href = url;
  link.download = name;
  link.click();
  // The download starts after this task, so the address must outlive it.
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

/**
 * The report exactly as it is exported. Its first line is the subject. What a person typed is always
 * indented, so a line that is not indented is a heading.
 */
const ReportText: FC<{ text: string }> = ({ text }) => {
  const [subject, ...lines] = text.trimEnd().split("\n");
  return (
    <div className="wrap-anywhere">
      <h2 className="text-xl font-bold">{subject}</h2>
      {lines.map((line, index) => {
        // biome-ignore lint/suspicious/noArrayIndexKey: the lines of a finished text never move.
        if (line === "") return <div key={index} className="h-4" aria-hidden />;
        return line.startsWith("  ") ? (
          // biome-ignore lint/suspicious/noArrayIndexKey: the lines of a finished text never move.
          <p key={index}>{line.slice(2)}</p>
        ) : (
          // biome-ignore lint/suspicious/noArrayIndexKey: the lines of a finished text never move.
          <p key={index} className={index === 1 ? "text-muted" : "font-bold"}>
            {line}
          </p>
        );
      })}
    </div>
  );
};

type FinishProps = {
  report: ReportDto;
  request: ReportRequest;
  example: boolean;
};

/** Saving and sending, which open once the person has read the report. */
const Finish: FC<FinishProps> = ({ report, request, example }) => {
  const [reviewed, setReviewed] = useState(false);
  const [notice, setNotice] = useState("");
  const [saving, setSaving] = useState(false);

  const download = async (format: ExportFormat) => {
    setSaving(true);
    try {
      save(await exportReport(request, format), FILE_NAMES[format]);
      setNotice("Saved to your downloads.");
    } catch (error) {
      setNotice(error instanceof ApiError ? error.message : "The file could not be saved.");
    } finally {
      setSaving(false);
    }
  };
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(report.text);
      setNotice("Copied. Paste it into an email or a web form.");
    } catch {
      setNotice("Your browser did not allow copying. Save it as text instead.");
    }
  };

  return (
    <>
      <label className="choice">
        <input
          type="checkbox"
          checked={reviewed}
          onChange={(event) => setReviewed(event.target.checked)}
        />
        I read the report and nothing private is left in it
      </label>

      {reviewed && (
        <>
          <section aria-labelledby="save">
            <h2 id="save" className="section-title">
              Keep a Copy
            </h2>
            <p className="mt-2 text-muted">
              Scambuster does not store your report. It is gone when you close this page.
            </p>
            <div className="mt-4 flex flex-col gap-3 sm:flex-row sm:flex-wrap">
              <Button disabled={saving} onClick={() => download("html")}>
                <LuDownload aria-hidden />
                {report.screenshot ? "Save With Screenshot" : "Save as a Page"}
              </Button>
              <Button variant="secondary" disabled={saving} onClick={() => download("text")}>
                <LuDownload aria-hidden />
                Save as Text
              </Button>
              <Button variant="secondary" onClick={copy}>
                <LuCopy aria-hidden />
                Copy Text
              </Button>
            </div>
            <p role="status" className="mt-3 min-h-6 font-semibold">
              {notice}
            </p>
          </section>

          {example ? (
            <section aria-labelledby="send">
              <h2 id="send" className="section-title">
                That Is How It Works
              </h2>
              <p className="mt-2 text-muted">
                With a real message, the official contacts to send it to appear here.
              </p>
              <ButtonLink to={path.examples} variant="secondary" className="mt-4">
                See Another Example
              </ButtonLink>
            </section>
          ) : (
            <section aria-labelledby="send">
              <h2 id="send" className="section-title">
                Now Send It Yourself
              </h2>
              <p className="mt-2 text-muted">
                Nothing has been sent. Start with the bank. An email address opens your own mail app
                with the report in it. Attach the saved file if you have a screenshot.
              </p>
              <ul className="mt-5 grid gap-4 md:grid-cols-2">
                {report.channels.map((channel) => (
                  <ChannelCard key={channel.name} channel={channel} email={report} />
                ))}
              </ul>
            </section>
          )}
        </>
      )}
    </>
  );
};

const Review: FC<FinishProps> = ({ report, request, example }) => (
  <>
    <article aria-label="Your report" className="panel">
      <ReportText text={report.text} />
      {report.screenshot && (
        <img
          src={`data:${report.screenshot.mediaType};base64,${report.screenshot.data}`}
          width={report.screenshot.width}
          height={report.screenshot.height}
          alt="The cleaned screenshot"
          className="mt-4 h-auto max-h-[70vh] w-auto max-w-full rounded-lg border border-line"
        />
      )}
    </article>

    {report.removed.length > 0 && (
      <p className="flex gap-3">
        <LuShieldCheck aria-hidden className="mt-1 shrink-0 text-ok" />
        <span>
          <strong>Taken out for you:</strong> {report.removed.join(", ")}. Check that nothing else
          private is left.
        </span>
      </p>
    )}
    {report.clues.length > 0 && (
      <p className="flex gap-3">
        <LuEye aria-hidden className="mt-1 shrink-0 text-muted" />
        <span>
          The clues come from the text of the address alone. They are a reason to look closer, not
          proof.
        </span>
      </p>
    )}

    <Finish report={report} request={request} example={example} />
  </>
);

/** A field the API refused that the person can go back and correct. */
type Refusal = { field: string; message: string };

function isRefusal(value: unknown): value is Refusal {
  return typeof value === "object" && value !== null && "field" in value;
}

/** Prepares the preview, or throws a `Refusal` for a field the person can fix. */
async function prepare(
  draft: Draft & { arrival: ArrivalDto },
  signal: AbortSignal
): Promise<{ report: ReportDto; request: ReportRequest }> {
  const request = await reportRequest(draft);
  try {
    return { report: await previewReport(request, signal), request };
  } catch (error) {
    if (error instanceof ApiError && error.field) {
      throw { field: error.field, message: error.message } satisfies Refusal;
    }
    throw error;
  }
}

const ReviewPage: FC = () => {
  const { draft, setProblem } = useDraft();
  const navigate = useNavigate();
  const [preview, setPreview] = useState<Preview>({ state: "loading" });
  const [attempt, setAttempt] = useState(0);

  // biome-ignore lint/correctness/useExhaustiveDependencies: a new attempt asks again.
  useEffect(() => {
    if (!isReady(draft)) return;
    const controller = new AbortController();
    setPreview({ state: "loading" });
    prepare(draft, controller.signal)
      .then((ready) => setPreview({ state: "ready", ...ready }))
      .catch((error: unknown) => {
        if (controller.signal.aborted) return;
        if (isRefusal(error)) {
          setProblem(error);
          navigate(fieldStep(error.field), { replace: true });
          return;
        }
        const message =
          error instanceof ApiError ? error.message : "The report could not be prepared.";
        setPreview({ state: "failed", message });
      });
    return () => controller.abort();
  }, [draft, attempt, navigate, setProblem]);

  return (
    <div className="flex flex-col gap-8">
      <PageTitle page="Review the Report" />
      <div>
        <h1 className="page-title">Read Your Report</h1>
        <p className="mt-3 text-muted">
          This is exactly what others will see. Go back to any step to change it.
        </p>
      </div>
      {preview.state === "loading" && <DefaultLoading label="Preparing your report" />}
      {preview.state === "failed" && (
        <LoadError message={preview.message} onRetry={() => setAttempt(attempt + 1)} />
      )}
      {preview.state === "ready" && (
        <Review report={preview.report} request={preview.request} example={draft.example} />
      )}
      {preview.state !== "loading" && (
        <ButtonLink to={path.reportScreenshot} variant="secondary" className="sm:self-start">
          Back
        </ButtonLink>
      )}
    </div>
  );
};

export default ReviewPage;
