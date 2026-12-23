import { submittedSchema } from "@scambuster/contracts";
import { useGuidance } from "@web/api/routes/guidance";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { LoadError } from "@web/components/Load/LoadError";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import { HELPLINE } from "@web/emergency";
import type { FC } from "react";
import { LuCheck } from "react-icons/lu";
import { useLocation } from "react-router-dom";

/** What to do next. After a report was stored, it also says thank you and starts with that bank. */
const HelpPage: FC = () => {
  const { data: guidance, error, refetch } = useGuidance();
  const { state } = useLocation();
  // Set only by the form, from the answer of the server.
  const submitted = submittedSchema.safeParse(state).data;
  const channels = submitted?.channels ?? guidance?.channels;

  return (
    <>
      {submitted ? (
        <>
          <PageTitle page="Report Submitted" />
          <LuCheck
            aria-hidden
            className="mb-3 size-12 rounded-full bg-ok stroke-[2.5] p-2.5 text-on-accent"
          />
          <h1 className="page-title">Thank You, Your Report Is Submitted</h1>
          <p className="mt-3 text-muted">
            Scambuster has it. Your bank and the police don't yet, so tell them too.
          </p>
        </>
      ) : (
        <>
          <PageTitle page="Get Help" />
          <h1 className="page-title">Get Help</h1>
        </>
      )}

      <a
        href={`tel:${HELPLINE}`}
        className="mt-8 flex min-h-14 items-center justify-center rounded-lg bg-accent-strong px-5 py-2.5 text-center font-bold text-on-accent hover:brightness-95"
      >
        Lost Money? Call {HELPLINE} Now
      </a>
      <p className="mt-2.5 text-[0.9375rem] text-muted">
        The national cyber fraud helpline. The sooner you call, the better the chance to stop the
        money.
      </p>

      {channels && (
        <section className="mt-9">
          <h2 className="section-title">
            {submitted ? "Where Else To Report It" : "Where To Report It"}
          </h2>
          <ul className="mt-3 divide-y divide-line border-y border-line">
            {channels.map(({ name, purpose, contact }) => (
              <li key={name} className="py-4">
                <h3 className="font-bold">{name}</h3>
                <p className="text-muted">{purpose}</p>
                {contact && (
                  <a
                    href={contact.href}
                    {...(contact.href.startsWith("https:") && {
                      target: "_blank",
                      rel: "noreferrer",
                    })}
                    className="text-link inline-block py-2 wrap-anywhere"
                  >
                    {contact.label}
                  </a>
                )}
              </li>
            ))}
          </ul>
        </section>
      )}

      {guidance && (
        <section className="mt-9">
          <h2 className="section-title">Keep Your Money Safe</h2>
          <div className="mt-5 divide-y divide-line border-t border-line">
            {guidance.guides.map(({ title, steps }) => (
              <div key={title} className="py-5">
                <h3 className="font-bold">{title}</h3>
                <ol className="mt-2 flex list-decimal flex-col gap-2 pl-7">
                  {steps.map((step) => (
                    <li key={step}>{step}</li>
                  ))}
                </ol>
              </div>
            ))}
          </div>
        </section>
      )}

      {!guidance && (
        <div className="mt-9">
          {error ? (
            <LoadError message={error.message} onRetry={() => refetch()} />
          ) : (
            <DefaultLoading />
          )}
        </div>
      )}
    </>
  );
};

export default HelpPage;
