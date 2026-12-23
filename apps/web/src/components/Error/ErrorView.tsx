import genericErrorIllustration from "@web/assets/images/generic-error.svg";
import Button from "@web/components/Button/Button";
import { CenteredPage } from "@web/components/Layout/CenteredPage";
import { HELPLINE } from "@web/emergency";
import path from "@web/routes/path";
import type { FC } from "react";

type ErrorViewProps = {
  onRetry: () => void;
};

export const ErrorView: FC<ErrorViewProps> = ({ onRetry }) => {
  return (
    <CenteredPage>
      <img src={genericErrorIllustration} alt="" className="mx-auto mb-6 h-48 w-auto" />
      <h1 className="page-title">Something Went Wrong</h1>
      <p className="mt-3 text-muted">
        An unexpected error stopped this page. If money left your account, call{" "}
        <a href={`tel:${HELPLINE}`} className="text-link">
          {HELPLINE}
        </a>{" "}
        now.
      </p>

      <div className="mt-6 flex flex-col gap-3 sm:flex-row sm:justify-center">
        <Button onClick={onRetry}>Try Again</Button>
        {/* A full load: moving to another page alone would keep this view open. */}
        <Button onClick={() => window.location.assign(path.report)} variant="secondary">
          Report A Link
        </Button>
      </div>
    </CenteredPage>
  );
};
