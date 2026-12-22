import { useDraft } from "@web/report/DraftContext";
import type { FC, InputHTMLAttributes, ReactNode, TextareaHTMLAttributes } from "react";

function useField(name: string, hinted: boolean) {
  const { problem } = useDraft();
  const message = problem?.field === name ? problem.message : null;
  const described = [hinted && `${name}-hint`, message && `${name}-problem`].filter(Boolean);
  return {
    message,
    attributes: {
      id: name,
      name,
      "aria-invalid": message !== null,
      "aria-describedby": described.join(" ") || undefined,
    },
  };
}

type FieldProps = {
  name: string;
  label: string;
  hint?: ReactNode;
  optional?: boolean;
};

const Label: FC<FieldProps> = ({ name, label, hint, optional }) => (
  <>
    <label htmlFor={name} className="field-label">
      {label}
      {optional && <span className="font-normal text-muted"> (optional)</span>}
    </label>
    {hint && (
      <p id={`${name}-hint`} className="field-hint">
        {hint}
      </p>
    )}
  </>
);

type FieldProblemProps = { name: string };

/** What the API said about this field. */
export const FieldProblem: FC<FieldProblemProps> = ({ name }) => {
  const { message } = useField(name, false);
  if (!message) return null;
  return (
    <p id={`${name}-problem`} role="alert" className="field-error">
      {message}
    </p>
  );
};

type TextFieldProps = FieldProps & Omit<InputHTMLAttributes<HTMLInputElement>, "name">;

export const TextField: FC<TextFieldProps> = ({
  name,
  label,
  hint,
  optional,
  className = "",
  ...rest
}) => {
  const { attributes } = useField(name, Boolean(hint));
  return (
    <div>
      <Label name={name} label={label} hint={hint} optional={optional} />
      <input
        required={!optional}
        autoComplete="off"
        className={`field-input ${className}`}
        {...rest}
        {...attributes}
      />
      <FieldProblem name={name} />
    </div>
  );
};

type TextAreaProps = FieldProps & Omit<TextareaHTMLAttributes<HTMLTextAreaElement>, "name">;

export const TextArea: FC<TextAreaProps> = ({ name, label, hint, optional, ...rest }) => {
  const { attributes } = useField(name, Boolean(hint));
  return (
    <div>
      <Label name={name} label={label} hint={hint} optional={optional} />
      <textarea required={!optional} rows={4} className="field-input" {...rest} {...attributes} />
      <FieldProblem name={name} />
    </div>
  );
};
