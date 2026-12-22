import type { ArrivalDto } from "@scambuster/contracts";
import { useBanks } from "@web/api/routes/guidance";
import Button from "@web/components/Button/Button";
import { FieldProblem, TextField } from "@web/components/Form/Field";
import { PageTitle } from "@web/components/Layout/PageTitle";
import { useDraft } from "@web/report/DraftContext";
import { ARRIVAL_LABELS, isListed, localTime } from "@web/report/draft";
import path from "@web/routes/path";
import { type FC, useState } from "react";
import { useNavigate } from "react-router-dom";

const ARRIVALS = Object.entries(ARRIVAL_LABELS) as [ArrivalDto, string][];

/** The listed banks to pick from, or a name to type. Only a name when the list did not load. */
const BankField: FC = () => {
  const { draft, change } = useDraft();
  const { data: banks = [] } = useBanks();
  const listed = isListed(draft.bank, banks);
  const [typing, setTyping] = useState(false);
  const other = typing || (draft.bank !== "" && !listed);

  const name = (
    <TextField
      name="bank"
      label={banks.length > 0 ? "Name of the Bank" : "Which Bank Does It Claim to Be?"}
      value={listed ? "" : draft.bank}
      onChange={(event) => change({ bank: event.target.value })}
    />
  );
  if (banks.length === 0) return name;

  return (
    <fieldset>
      <legend className="field-label">Which Bank Does It Claim to Be?</legend>
      <div className="mt-2 grid gap-2 sm:grid-cols-2">
        {banks.map((bank) => (
          <label key={bank.id} className="choice">
            <input
              type="radio"
              name="bankChoice"
              required
              checked={!other && draft.bank === bank.id}
              onChange={() => {
                setTyping(false);
                change({ bank: bank.id });
              }}
            />
            {bank.name}
          </label>
        ))}
        <label className="choice">
          <input
            type="radio"
            name="bankChoice"
            required
            checked={other}
            onChange={() => {
              setTyping(true);
              change({ bank: "" });
            }}
          />
          Another Bank
        </label>
      </div>
      {other && <div className="mt-4">{name}</div>}
    </fieldset>
  );
};

const MessagePage: FC = () => {
  const { draft, change } = useDraft();
  const navigate = useNavigate();

  return (
    <form
      className="flex flex-col gap-8"
      onSubmit={(event) => {
        event.preventDefault();
        navigate(path.reportDetails);
      }}
    >
      <PageTitle page="Report the Message" />
      <h1 className="page-title">What Did You Get?</h1>

      <TextField
        name="link"
        label="The Suspicious Address"
        hint="Press and hold the link in the message and choose Copy, or type it out. Do not open it."
        className="specimen"
        placeholder="yourbank-kyc.example/login"
        inputMode="url"
        autoCapitalize="none"
        autoCorrect="off"
        spellCheck={false}
        value={draft.link}
        onChange={(event) => change({ link: event.target.value })}
      />

      <BankField />

      <fieldset>
        <legend className="field-label">How Did It Reach You?</legend>
        <div className="mt-2 grid grid-cols-2 gap-2 sm:grid-cols-3">
          {ARRIVALS.map(([arrival, label]) => (
            <label key={arrival} className="choice">
              <input
                type="radio"
                name="arrival"
                required
                checked={draft.arrival === arrival}
                onChange={() => change({ arrival })}
              />
              {label}
            </label>
          ))}
        </div>
        <FieldProblem name="arrival" />
      </fieldset>

      <div className="grid gap-8 sm:grid-cols-2 sm:gap-5">
        <div>
          <TextField
            name="receivedAt"
            label="When Did It Come?"
            type="datetime-local"
            value={draft.receivedAt}
            onChange={(event) => change({ receivedAt: event.target.value })}
          />
          <button
            type="button"
            className="text-link mt-1 min-h-11"
            onClick={() => change({ receivedAt: localTime(new Date()) })}
          >
            Just Now
          </button>
        </div>
        <TextField
          name="sender"
          label="Who Sent It?"
          optional
          placeholder="Number, name or email shown"
          value={draft.sender}
          onChange={(event) => change({ sender: event.target.value })}
        />
      </div>

      <Button type="submit" className="sm:self-end">
        Next: Details
      </Button>
    </form>
  );
};

export default MessagePage;
