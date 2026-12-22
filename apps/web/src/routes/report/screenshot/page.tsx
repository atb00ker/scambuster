import Button, { ButtonLink } from "@web/components/Button/Button";
import { FieldProblem } from "@web/components/Form/Field";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { HideAreas } from "@web/components/Screenshot/HideAreas";
import { useDraft } from "@web/report/DraftContext";
import path from "@web/routes/path";
import type { FC } from "react";
import { LuImagePlus } from "react-icons/lu";

const ScreenshotPage: FC = () => {
  const { draft, change, setProblem } = useDraft();
  const { picture } = draft;

  return (
    <div className="flex flex-col gap-8">
      <PageTitle page="Report Screenshot" />
      <div>
        <h1 className="page-title">Add a Screenshot</h1>
        <p className="mt-3 text-muted">
          Optional. A picture of the message is enough. Never open the page again to take one.
        </p>
      </div>

      <div>
        <label
          className={
            picture
              ? "text-link inline-flex min-h-11 cursor-pointer items-center gap-2 has-focus-visible:outline-3"
              : "flex min-h-48 cursor-pointer flex-col items-center justify-center gap-3 rounded-xl border-2 border-dashed border-edge bg-surface p-6 text-center font-semibold hover:bg-raised has-focus-visible:outline-3 has-focus-visible:outline-accent"
          }
        >
          {!picture && <LuImagePlus aria-hidden className="size-8 text-accent" />}
          {picture ? "Choose Another Picture" : "Choose a Picture"}
          {!picture && <span className="font-normal text-muted">PNG, JPEG or WebP</span>}
          <input
            type="file"
            name="screenshot"
            accept="image/png,image/jpeg,image/webp"
            className="sr-only"
            aria-describedby="screenshot-problem"
            onChange={(event) => {
              const file = event.target.files?.[0];
              // So that choosing the same file again counts as a change.
              event.target.value = "";
              if (file) {
                change({ picture: { file, url: URL.createObjectURL(file), hiddenAreas: [] } });
              }
            }}
          />
        </label>
        <FieldProblem name="screenshot" />
      </div>

      {picture && (
        <section aria-labelledby="hide">
          <h2 id="hide" className="section-title">
            Black Out What Is Private
          </h2>
          <p className="mt-2 mb-5 text-muted">
            Drag over your name, account number, balance and any code. What is under a black area is
            gone from the report for good.
          </p>
          <HideAreas
            key={picture.url}
            picture={picture}
            onChange={(hiddenAreas) => change({ picture: { ...picture, hiddenAreas } })}
            onUnreadable={() => {
              change({ picture: null });
              setProblem({
                field: "screenshot",
                message: "This file cannot be shown. Choose a PNG, JPEG or WebP picture.",
              });
            }}
          />
          <Button variant="secondary" className="mt-3" onClick={() => change({ picture: null })}>
            Remove the Picture
          </Button>
        </section>
      )}

      <div className="flex flex-col-reverse gap-3 sm:flex-row sm:justify-between">
        <ButtonLink to={path.reportDetails} variant="secondary">
          Back
        </ButtonLink>
        <ButtonLink to={path.reportReview}>
          {picture ? "Next: Review" : "Continue Without One"}
        </ButtonLink>
      </div>
    </div>
  );
};

export default ScreenshotPage;
