import type { FC } from "react";

type JarMarkProps = {
  className?: string;
  /** Lets the hook swing, while something loads. */
  swinging?: boolean;
};

/** The mark: a phishing hook under a glass jar, looked at but never touched. */
export const JarMark: FC<JarMarkProps> = ({ className, swinging = false }) => (
  <svg viewBox="0 0 128 128" className={className} aria-hidden="true">
    <path
      d="M34 102V60a30 30 0 0 1 60 0v42"
      fill="none"
      stroke="currentColor"
      strokeWidth="7"
      strokeLinecap="round"
    />
    <circle cx="64" cy="23" r="6" fill="currentColor" />
    <rect x="20" y="100" width="88" height="10" rx="5" fill="currentColor" />
    <path
      d="M44 62a20 20 0 0 1 10-16"
      fill="none"
      stroke="currentColor"
      strokeWidth="3.5"
      strokeLinecap="round"
      opacity=".45"
    />
    <g className={swinging ? "hook-swing" : undefined} fill="none" stroke="var(--color-hook)">
      <circle cx="72" cy="46" r="4.5" strokeWidth="4" />
      <path
        d="M72 51V80a11 11 0 0 1-22 0v-6l8 5"
        strokeWidth="7"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </g>
  </svg>
);
