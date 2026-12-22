import type { ObservationDto } from "@scambuster/contracts";
import Button, { ButtonLink } from "@web/components/Button/Button";
import { TextArea } from "@web/components/Form/Field";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { useDraft } from "@web/report/DraftContext";
import { OBSERVATION_LABELS } from "@web/report/draft";
import path from "@web/routes/path";
import type { FC } from "react";
import { useNavigate } from "react-router-dom";

const OBSERVATIONS = Object.entries(OBSERVATION_LABELS) as [ObservationDto, string][];

const DetailsPage: FC = () => {
  const { draft, change } = useDraft();
  const { observations } = draft;
  const navigate = useNavigate();

  return (
    <form
      className="flex flex-col gap-8"
      onSubmit={(event) => {
        event.preventDefault();
        navigate(path.reportScreenshot);
      }}
    >
      <PageTitle page="Report Details" />
      <div>
        <h1 className="page-title">What Did You Notice?</h1>
        <p className="mt-3 text-muted">
          Go by what you remember. Leave out anything you did not see, and do not go back to look.
        </p>
      </div>

      <fieldset>
        <legend className="field-label">
          What You Saw <span className="font-normal text-muted">(optional)</span>
        </legend>
        <div className="mt-2 grid gap-2 sm:grid-cols-2">
          {OBSERVATIONS.map(([observation, label]) => (
            <label key={observation} className="choice">
              <input
                type="checkbox"
                checked={observations.includes(observation)}
                onChange={(event) =>
                  change({
                    observations: event.target.checked
                      ? [...observations, observation]
                      : observations.filter((seen) => seen !== observation),
                  })
                }
              />
              {label}
            </label>
          ))}
        </div>
      </fieldset>

      <TextArea
        name="description"
        label="What Happened"
        hint="Only what you saw or did yourself."
        optional
        value={draft.description}
        onChange={(event) => change({ description: event.target.value })}
      />

      <TextArea
        name="suspicion"
        label="What You Think Is Going On"
        hint="Your guess. The report keeps it apart from what you saw."
        optional
        rows={3}
        value={draft.suspicion}
        onChange={(event) => change({ suspicion: event.target.value })}
      />

      <label className="choice items-start">
        <input
          type="checkbox"
          className="mt-0.5"
          checked={draft.keepLinkDetails}
          onChange={(event) => change({ keepLinkDetails: event.target.checked })}
        />
        <span>
          Keep the full address
          <span className="mt-0.5 block text-sm font-normal text-muted">
            The part after ? or # is left out, because it often tells the sender who you are.
          </span>
        </span>
      </label>

      <div className="flex flex-col-reverse gap-3 sm:flex-row sm:justify-between">
        <ButtonLink to={path.report} variant="secondary">
          Back
        </ButtonLink>
        <Button type="submit">Next: Screenshot</Button>
      </div>
    </form>
  );
};

export default DetailsPage;
