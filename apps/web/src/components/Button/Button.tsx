import type { ButtonHTMLAttributes, FC } from "react";
import { Link, type LinkProps } from "react-router-dom";

type ButtonVariant = "primary" | "secondary";

const BASE_CLASSES =
  "inline-flex min-h-13 items-center justify-center gap-2 rounded-lg px-5 py-2.5 text-center font-bold hover:brightness-95 disabled:cursor-not-allowed disabled:opacity-60";

const VARIANT_CLASSES: Record<ButtonVariant, string> = {
  primary: "bg-accent-strong text-on-accent",
  secondary: "border border-field bg-surface text-fg",
};

type ButtonProps = {
  variant?: ButtonVariant;
} & ButtonHTMLAttributes<HTMLButtonElement>;

const Button: FC<ButtonProps> = ({
  className = "",
  variant = "primary",
  type = "button",
  ...rest
}) => (
  <button
    type={type}
    className={`${BASE_CLASSES} ${VARIANT_CLASSES[variant]} ${className}`}
    {...rest}
  />
);

type ButtonLinkProps = {
  variant?: ButtonVariant;
} & LinkProps;

/** A link to another screen that looks like a button. */
export const ButtonLink: FC<ButtonLinkProps> = ({
  className = "",
  variant = "primary",
  ...rest
}) => <Link className={`${BASE_CLASSES} ${VARIANT_CLASSES[variant]} ${className}`} {...rest} />;

export default Button;
