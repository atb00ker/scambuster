import type { GuideDto } from "@scambuster/contracts";
import { useBanks, useGuidance } from "@web/api/routes/guidance";
import { ButtonLink } from "@web/components/Button/Button";
import { ChannelCard } from "@web/components/Channel/ChannelCard";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { LoadError } from "@web/components/Load/LoadError";
import { DefaultLoading } from "@web/components/Suspense/DefaultLoading";
import path from "@web/routes/path";
import type { FC } from "react";
import { LuChevronDown } from "react-icons/lu";
import { useLocation, useNavigate } from "react-router-dom";

function day(date: string): string {
  return new Date(date).toLocaleDateString("en-IN", { dateStyle: "long", timeZone: "UTC" });
}

type GuideProps = {
  guide: GuideDto;
  open: boolean;
  onToggle: () => void;
};

const Guide: FC<GuideProps> = ({ guide, open, onToggle }) => (
  <details
    open={open}
    onToggle={(event) => {
      if (event.currentTarget.open !== open) onToggle();
    }}
    className="group border-b border-line last:border-b-0"
  >
    <summary className="flex min-h-16 cursor-pointer list-none items-center gap-3 px-5 py-3 text-lg font-semibold hover:bg-raised sm:px-6">
      <span className="flex-1">{guide.title}</span>
      {guide.urgent && <span className="text-base text-accent">Act now</span>}
      <LuChevronDown aria-hidden className="shrink-0 text-muted group-open:rotate-180" />
    </summary>
    <ol className="flex flex-col gap-4 px-5 pt-2 pb-6 sm:px-6">
      {guide.steps.map((step, index) => (
        <li key={step} className="flex gap-4">
          <span
            aria-hidden
            className="flex size-8 shrink-0 items-center justify-center rounded-full bg-tint font-bold text-accent"
          >
            {index + 1}
          </span>
          <p className="pt-0.5">{step}</p>
        </li>
      ))}
    </ol>
  </details>
);

const Banks: FC = () => {
  const { data } = useBanks();
  if (!data) return null;
  return (
    <section aria-labelledby="banks">
      <h2 id="banks" className="section-title">
        Report a Fake Page to a Bank
      </h2>
      <p className="mt-2 text-muted">
        For any other bank, use the number printed on your card or passbook.
      </p>
      <ul className="mt-5 grid gap-4 md:grid-cols-2 lg:grid-cols-3">
        {data.map((bank) => (
          <ChannelCard
            key={bank.id}
            channel={{
              kind: "bank",
              name: bank.name,
              purpose: "Takes reports about fake pages and messages.",
              phone: bank.fraudPhone,
              email: bank.phishingEmail,
              website: bank.website,
              source: bank.source,
            }}
          />
        ))}
      </ul>
    </section>
  );
};

const Guidance: FC = () => {
  const { data, error, refetch } = useGuidance();
  const situation = useLocation().hash.slice(1);
  const navigate = useNavigate();

  if (error) return <LoadError message={error.message} onRetry={() => refetch()} />;
  if (!data) return <DefaultLoading />;

  return (
    <>
      <section aria-label="Next steps">
        <div className="overflow-hidden rounded-xl border border-line bg-surface">
          {data.guides.map((guide) => {
            const open = guide.situation === situation;
            return (
              <Guide
                key={guide.situation}
                guide={guide}
                open={open}
                onToggle={() => navigate({ hash: open ? "" : guide.situation }, { replace: true })}
              />
            );
          })}
        </div>
        <ButtonLink to={path.report} variant="secondary" className="mt-5">
          Prepare a Report
        </ButtonLink>
      </section>

      <section aria-labelledby="channels">
        <h2 id="channels" className="section-title">
          Official Places to Report
        </h2>
        <p className="mt-2 text-muted">
          Contacts were last checked on {day(data.checkedOn)}. Type an address yourself if you are
          not sure.
        </p>
        <ul className="mt-5 grid gap-4 md:grid-cols-2 lg:grid-cols-3">
          {data.channels.map((channel) => (
            <ChannelCard key={channel.name} channel={channel} />
          ))}
        </ul>
      </section>

      <Banks />

      <section aria-labelledby="words">
        <h2 id="words" className="section-title">
          Suspected Is Not Confirmed
        </h2>
        <dl className="mt-5 grid gap-6 md:grid-cols-3">
          {data.meanings.map(({ term, text }) => (
            <div key={term} className="border-l-4 border-line pl-4">
              <dt className="font-bold">{term}</dt>
              <dd className="mt-1 text-muted">{text}</dd>
            </div>
          ))}
        </dl>
      </section>
    </>
  );
};

const HelpPage: FC = () => (
  <div className="flex flex-col gap-10 sm:gap-14">
    <PageTitle page="Get Help" />
    <div className="-mb-4 max-w-2xl sm:-mb-6">
      <h1 className="page-title">What Happened?</h1>
      <p className="mt-3 text-lg text-muted">
        Pick the line that fits and follow the steps in order.
      </p>
    </div>
    <Guidance />
  </div>
);

export default HelpPage;
