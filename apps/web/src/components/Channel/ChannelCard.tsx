import type { ChannelDto, ChannelKindDto } from "@scambuster/contracts";
import { type Email, emailAddress } from "@web/report/email";
import type { FC } from "react";
import type { IconType } from "react-icons";
import {
  LuExternalLink,
  LuLandmark,
  LuMail,
  LuPhone,
  LuServer,
  LuShield,
  LuSiren,
} from "react-icons/lu";

const ICONS: Record<ChannelKindDto, IconType> = {
  bank: LuLandmark,
  police: LuSiren,
  government: LuShield,
  hosting: LuServer,
};

const ACTION_CLASSES =
  "inline-flex min-h-11 items-center gap-2 rounded-lg border border-edge px-3.5 py-2 font-semibold wrap-anywhere hover:bg-raised";

function hostname(website: string): string {
  return new URL(website).hostname.replace(/^www\./, "");
}

type ChannelCardProps = {
  channel: ChannelDto;
  /** Written into the person's own mail program. They send it. */
  email?: Email;
};

/** An official contact with the page it was read on. */
export const ChannelCard: FC<ChannelCardProps> = ({ channel, email }) => {
  const Icon = ICONS[channel.kind];
  return (
    <li className="panel flex flex-col gap-3">
      <h3 className="flex items-start gap-3 text-lg leading-snug font-bold">
        <Icon aria-hidden className="mt-0.5 size-5 shrink-0 text-accent" />
        {channel.name}
      </h3>
      <p className="text-muted">{channel.purpose}</p>
      <div className="flex flex-wrap gap-2 empty:hidden">
        {channel.phone && (
          <a href={`tel:${channel.phone.replaceAll(" ", "")}`} className={ACTION_CLASSES}>
            <LuPhone aria-hidden className="shrink-0" />
            {channel.phone}
          </a>
        )}
        {channel.email && (
          <a href={emailAddress(channel.email, email)} className={ACTION_CLASSES}>
            <LuMail aria-hidden className="shrink-0" />
            {channel.email}
          </a>
        )}
        {channel.website && (
          <a href={channel.website} target="_blank" rel="noreferrer" className={ACTION_CLASSES}>
            <LuExternalLink aria-hidden className="shrink-0" />
            {hostname(channel.website)}
          </a>
        )}
      </div>
      {channel.source && (
        <p className="text-sm text-muted">
          Contact from{" "}
          <a href={channel.source} target="_blank" rel="noreferrer" className="underline">
            {hostname(channel.source)}
          </a>
        </p>
      )}
    </li>
  );
};
