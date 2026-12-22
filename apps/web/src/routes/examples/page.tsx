import type { DemonstrationDto } from "@scambuster/contracts";
import { useDemonstrations } from "@web/api/routes/guidance";
import Button from "@web/components/Button/Button";
import { ConfirmDialog } from "@web/components/Dialog/ConfirmDialog";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { LoadError } from "@web/components/Load/LoadError";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { useDraft } from "@web/report/DraftContext";
import { ARRIVAL_LABELS, exampleDraft, hasContent } from "@web/report/draft";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { useNavigate } from "react-router-dom";

type ExampleProps = {
  example: DemonstrationDto;
  onTry: () => void;
};

const Example: FC<ExampleProps> = ({ example, onTry }) => {
  const [revealed, setRevealed] = useState(false);
  const { arrival, sender } = example.report;
  return (
    <li className="grid gap-6 border-t border-line pt-8 md:grid-cols-2 md:gap-10">
      <div>
        <h2 className="section-title">{example.title}</h2>
        <figure className="mt-5">
          <figcaption className="text-sm text-muted">
            {ARRIVAL_LABELS[arrival]}
            {sender && ` from ${sender}`}
          </figcaption>
          <blockquote className="mt-2 max-w-md rounded-2xl rounded-tl-sm bg-raised px-5 py-4 wrap-anywhere">
            {example.message}
          </blockquote>
        </figure>
      </div>
      <div className="flex flex-col items-start gap-5 md:pt-1">
        {revealed ? (
          <div>
            <h3 className="font-bold">What Gives It Away</h3>
            <ul className="mt-3 flex list-disc flex-col gap-2 pl-5 marker:text-accent">
              {example.lessons.map((lesson) => (
                <li key={lesson}>{lesson}</li>
              ))}
            </ul>
          </div>
        ) : (
          <>
            <p className="text-muted">Look at the message first. What would make you stop?</p>
            <Button onClick={() => setRevealed(true)}>Show What Gives It Away</Button>
          </>
        )}
        <Button variant="secondary" onClick={onTry}>
          Try It as a Report
        </Button>
      </div>
    </li>
  );
};

const Examples: FC = () => {
  const { data, error, refetch } = useDemonstrations();
  const { draft, replace } = useDraft();
  const navigate = useNavigate();
  const [waiting, setWaiting] = useState<DemonstrationDto | null>(null);

  const open = (example: DemonstrationDto) => {
    replace(exampleDraft(example));
    navigate(path.report);
  };

  if (error) return <LoadError message={error.message} onRetry={() => refetch()} />;
  if (!data) return <DefaultLoading />;

  return (
    <>
      <ul className="flex flex-col gap-10">
        {data.map((example) => (
          <Example
            key={example.id}
            example={example}
            onTry={() =>
              hasContent(draft) && !draft.example ? setWaiting(example) : open(example)
            }
          />
        ))}
      </ul>
      {waiting && (
        <ConfirmDialog
          title="Replace Your Report?"
          text="The example takes the place of what you filled in. Your own text cannot be brought back."
          action="Replace It"
          onConfirm={() => open(waiting)}
          onClose={() => setWaiting(null)}
        />
      )}
    </>
  );
};

const ExamplesPage: FC = () => (
  <div className="flex flex-col gap-10">
    <PageTitle page="Examples" />
    <div className="max-w-2xl">
      <h1 className="page-title">Can You Spot the Fake?</h1>
      <p className="mt-3 text-lg text-muted">
        These messages and the bank in them are made up. The addresses lead nowhere.
      </p>
    </div>
    <Examples />
  </div>
);

export default ExamplesPage;
