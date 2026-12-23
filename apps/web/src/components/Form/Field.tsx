import type { FC, ReactNode } from "react";

/** A field that was refused, with the reason. */
export type Problem = { field: string; message: string };

type ControlProps = {
  id: string;
  name: string;
  required: boolean;
  className: string;
  "aria-invalid": boolean;
  "aria-describedby": string | undefined;
};

type FieldProps = {
  name: string;
  label: string;
  optional?: boolean;
  problem: Problem | null;
  /** Draws the input with the attributes that tie it to its label and problem. */
  children: (control: ControlProps) => ReactNode;
};

export const Field: FC<FieldProps> = ({ name, label, optional = false, problem, children }) => {
  const message = problem?.field === name ? problem.message : null;
  return (
    <div>
      <label htmlFor={name} className="field-label">
        {label}
        {optional && <span className="font-normal text-muted"> (optional)</span>}
      </label>
      {children({
        id: name,
        name,
        required: !optional,
        className: "field-input",
        "aria-invalid": message !== null,
        "aria-describedby": message ? `${name}-problem` : undefined,
      })}
      {message && (
        <p id={`${name}-problem`} role="alert" className="field-error">
          {message}
        </p>
      )}
    </div>
  );
};
