import Button from "@web/components/Button/Button";
import type { FC } from "react";

type LoadErrorProps = {
  message: string;
  onRetry: () => void;
};

export const LoadError: FC<LoadErrorProps> = ({ message, onRetry }) => (
  <div role="alert" className="panel flex flex-col items-start gap-4">
    <p>{message}</p>
    <Button variant="secondary" onClick={onRetry}>
      Try Again
    </Button>
  </div>
);
