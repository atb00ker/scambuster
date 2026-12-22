import { useGuidance } from "@web/api/routes/guidance";
import { JarMark } from "@web/components/Brand/JarMark";
import { ButtonLink } from "@web/components/Button/Button";
import { PageTitle } from "@web/components/Layout/PageTitle";
import path from "@web/routes/path";
import type { FC } from "react";
import { LuChevronRight, LuFilePen, LuLifeBuoy } from "react-icons/lu";
import { Link } from "react-router-dom";

const STEPS = [
  {
    title: "Note What You Got",
    text: "Copy the address, name the bank it claims to be, and say how it reached you. Never open the page again.",
  },
  {
    title: "Hide What Is Private",
    text: "Card numbers, OTPs and passwords are taken out of your text. You black out the rest on your screenshot.",
  },
  {
    title: "Read It and Send It Yourself",
    text: "You get a finished report and the official contacts. Nothing leaves your hands until you send it.",
  },
];

/** A made-up address on show in the jar. `.example` can never be a real website. */
const Specimen: FC = () => (
  <figure className="mx-auto flex w-full max-w-sm flex-col items-center">
    <JarMark className="w-40 sm:w-56 lg:w-72" />
    <figcaption className="specimen -mt-1 rounded-md border border-line bg-surface px-4 py-2 text-center text-sm">
      hxxp://yourbank-kyc[.]example
    </figcaption>
  </figure>
);

const Situations: FC = () => {
  const { data } = useGuidance();
  if (!data) return null;
  return (
    <section aria-labelledby="situations">
      <h2 id="situations" className="section-title">
        What Happened?
      </h2>
      <ul className="mt-4 divide-y divide-line overflow-hidden rounded-xl border border-line bg-surface">
        {data.guides.map(({ situation, title, urgent }) => (
          <li key={situation}>
            <Link
              to={{ pathname: path.help, hash: situation }}
              className="flex min-h-14 items-center gap-3 px-5 py-3 hover:bg-raised"
            >
              <span className="flex-1">{title}</span>
              {urgent && <span className="font-semibold text-accent">Act now</span>}
              <LuChevronRight aria-hidden className="shrink-0 text-muted" />
            </Link>
          </li>
        ))}
      </ul>
    </section>
  );
};

const HomePage: FC = () => (
  <div className="flex flex-col gap-16 sm:gap-20">
    <PageTitle />
    <section className="grid items-center gap-10 md:grid-cols-[3fr_2fr]">
      <div>
        <h1 className="text-4xl leading-[1.1] font-bold tracking-tight sm:text-5xl lg:text-6xl">
          Got a link that says it is your bank?
        </h1>
        <p className="mt-5 max-w-xl text-lg text-muted">
          Do not open it. Turn it into a report for your bank and the authorities, without sharing
          anything private.
        </p>
        <div className="mt-8 flex flex-col gap-3 sm:flex-row">
          <ButtonLink to={path.report}>
            <LuFilePen aria-hidden />
            Prepare a Report
          </ButtonLink>
          <ButtonLink to={path.help} variant="secondary">
            <LuLifeBuoy aria-hidden />I Already Shared Something
          </ButtonLink>
        </div>
      </div>
      <Specimen />
    </section>

    <Situations />

    <section aria-labelledby="how">
      <h2 id="how" className="section-title">
        How a Report Works
      </h2>
      <ol className="mt-5 grid gap-8 md:grid-cols-3">
        {STEPS.map(({ title, text }, index) => (
          <li key={title} className="border-t-4 border-fg pt-4">
            <h3 className="text-lg font-bold">
              {index + 1}. {title}
            </h3>
            <p className="mt-2 text-muted">{text}</p>
          </li>
        ))}
      </ol>
      <p className="mt-8">
        Want to practice first?{" "}
        <Link to={path.examples} className="text-link">
          Look at three made-up messages
        </Link>
      </p>
    </section>
  </div>
);

export default HomePage;
