import { type Draft, EMPTY_DRAFT, hasContent } from "@web/report/draft";
import {
  createContext,
  type FC,
  type PropsWithChildren,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useState,
} from "react";

/** A field the API refused, with its message. */
export type Problem = { field: string; message: string };

type DraftState = {
  draft: Draft;
  problem: Problem | null;
  change: (part: Partial<Draft>) => void;
  /** Starts again with `next`, or with an empty report. */
  replace: (next?: Draft) => void;
  setProblem: (problem: Problem | null) => void;
};

const DraftContext = createContext<DraftState | null>(null);

/** Keeps the report while the person moves between screens. Nothing is written to the device. */
export const DraftProvider: FC<PropsWithChildren> = ({ children }) => {
  const [draft, setDraft] = useState(EMPTY_DRAFT);
  const [problem, setProblem] = useState<Problem | null>(null);
  const pictureUrl = draft.picture?.url;
  const unsaved = !draft.example && hasContent(draft);

  useEffect(() => {
    if (!pictureUrl) return;
    return () => URL.revokeObjectURL(pictureUrl);
  }, [pictureUrl]);

  useEffect(() => {
    if (!unsaved) return;
    const warn = (event: BeforeUnloadEvent) => event.preventDefault();
    window.addEventListener("beforeunload", warn);
    return () => window.removeEventListener("beforeunload", warn);
  }, [unsaved]);

  const change = useCallback((part: Partial<Draft>) => {
    setDraft((current) => ({ ...current, ...part }));
    setProblem((current) =>
      current && (current.field in part || (current.field === "screenshot" && "picture" in part))
        ? null
        : current
    );
  }, []);
  const replace = useCallback((next = EMPTY_DRAFT) => {
    setDraft(next);
    setProblem(null);
  }, []);
  const state = useMemo(
    () => ({ draft, problem, change, replace, setProblem }),
    [draft, problem, change, replace]
  );

  return <DraftContext value={state}>{children}</DraftContext>;
};

export function useDraft(): DraftState {
  const state = useContext(DraftContext);
  if (!state) throw new Error("useDraft needs a DraftProvider");
  return state;
}
