import type { ButtonHTMLAttributes, FC } from "react";
import { Link, type LinkProps } from "react-router-dom";

type ButtonVariant = "primary" | "secondary";

const BASE_CLASSES =
  "inline-flex min-h-12 items-center justify-center gap-2 rounded-lg px-5 py-2.5 text-center font-semibold transition-colors disabled:cursor-not-allowed disabled:opacity-50";

const VARIANT_CLASSES: Record<ButtonVariant, string> = {
  primary: "bg-accent text-on-accent enabled:hover:bg-accent-hover [a]:hover:bg-accent-hover",
  secondary: "border border-edge bg-surface text-fg enabled:hover:bg-raised [a]:hover:bg-raised",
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
