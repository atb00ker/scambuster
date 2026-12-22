import { ConfirmDialog } from "@web/components/Dialog/ConfirmDialog";
import { useDraft } from "@web/report/DraftContext";
import { hasContent, isReady } from "@web/report/draft";
import path from "@web/routes/path";
import { type FC, useEffect, useState } from "react";
import { LuGraduationCap, LuTriangleAlert } from "react-icons/lu";
import { Link, Navigate, Outlet, useLocation, useNavigate } from "react-router-dom";

const STEPS = [
  { to: path.report, label: "Message" },
  { to: path.reportDetails, label: "Details" },
  { to: path.reportScreenshot, label: "Screenshot" },
  { to: path.reportReview, label: "Review" },
];

type StepperProps = {
  current: number;
  /** The first step holds what a report needs, so every step can be opened. */
  ready: boolean;
};

const Stepper: FC<StepperProps> = ({ current, ready }) => (
  <nav aria-label="Report steps">
    <ol className="grid grid-cols-4 gap-1.5 sm:gap-3">
      {STEPS.map(({ to, label }, index) => {
        const bar = index <= current ? "border-accent" : "border-line";
        const text = index === current ? "font-bold text-fg" : "text-muted";
        const content = (
          <>
            <span className="hidden sm:inline">{index + 1}. </span>
            {label}
          </>
        );
        const className = `flex min-h-11 items-start border-t-4 pt-2 text-sm sm:text-base ${bar} ${text}`;
        return (
          <li key={to}>
            {ready || index === 0 ? (
              <Link
                to={to}
                aria-current={index === current ? "step" : undefined}
                className={`${className} hover:text-fg`}
              >
                {content}
              </Link>
            ) : (
              <span className={className}>{content}</span>
            )}
          </li>
        );
      })}
    </ol>
  </nav>
);

export const ReportLayout: FC = () => {
  const { draft, problem, replace } = useDraft();
  const { pathname } = useLocation();
  const navigate = useNavigate();
  const [clearing, setClearing] = useState(false);
  const current = STEPS.findIndex(({ to }) => to === pathname);
  const ready = isReady(draft);

  useEffect(() => {
    if (problem) document.getElementsByName(problem.field)[0]?.focus();
  }, [problem]);

  if (current > 0 && !ready) return <Navigate to={path.report} replace />;

  return (
    <div className="mx-auto flex max-w-3xl flex-col gap-8">
      <Stepper current={current} ready={ready} />
      {draft.example ? (
        <p className="flex gap-3 rounded-lg bg-raised px-4 py-3">
          <LuGraduationCap aria-hidden className="mt-1 shrink-0" />
          This is a made-up example to practice with. Do not send it to anyone.
        </p>
      ) : (
        <p className="flex gap-3 rounded-lg bg-tint px-4 py-3">
          <LuTriangleAlert aria-hidden className="mt-1 shrink-0 text-accent" />
          Never type a password, OTP, PIN, CVV or card number here. A report does not need them.
        </p>
      )}
      <Outlet />
      {hasContent(draft) && (
        <button
          type="button"
          className="min-h-11 self-center text-muted underline underline-offset-4 hover:text-fg"
          onClick={() => setClearing(true)}
        >
          Clear and Start Over
        </button>
      )}
      {clearing && (
        <ConfirmDialog
          title="Clear This Report?"
          text="Everything you filled in is removed. It cannot be brought back."
          action="Clear It"
          onConfirm={() => {
            replace();
            setClearing(false);
            navigate(path.report);
          }}
          onClose={() => setClearing(false)}
        />
      )}
    </div>
  );
};
