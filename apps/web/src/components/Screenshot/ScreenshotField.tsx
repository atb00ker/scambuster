import Button from "@web/components/Button/Button";
import type { Problem } from "@web/components/Form/Field";
import { HideAreas } from "@web/components/Screenshot/HideAreas";
import type { Picture } from "@web/report/draft";
import { type FC, useRef } from "react";
import { LuImage } from "react-icons/lu";

/** What the API accepts. */
const SIZE_MAX = 5 * 1024 * 1024;

type ScreenshotFieldProps = {
  picture: Picture | null;
  problem: Problem | null;
  onChange: (picture: Picture | null) => void;
  onProblem: (message: string) => void;
};

/** Adds one screenshot, then lets the person black out what is private in it. */
export const ScreenshotField: FC<ScreenshotFieldProps> = ({
  picture,
  problem,
  onChange,
  onProblem,
}) => {
  const input = useRef<HTMLInputElement>(null);
  const message = problem?.field === "screenshot" ? problem.message : null;

  const replace = (next: Picture | null) => {
    if (picture) URL.revokeObjectURL(picture.url);
    onChange(next);
  };

  return (
    <div>
      <input
        ref={input}
        type="file"
        name="screenshot"
        aria-label="Screenshot"
        accept="image/png,image/jpeg,image/webp"
        hidden
        onChange={({ target }) => {
          const file = target.files?.[0];
          // Lets the same file be picked again after it was removed.
          target.value = "";
          if (!file) return;
          if (file.size > SIZE_MAX) {
            onProblem("Use a screenshot of at most 5 MB.");
            return;
          }
          replace({ file, url: URL.createObjectURL(file), hiddenAreas: [] });
        }}
      />
      {picture ? (
        <div className="flex flex-col items-start gap-4">
          <p>Drag over anything private, such as your name or account number, to hide it.</p>
          <HideAreas
            key={picture.url}
            picture={picture}
            onChange={(hiddenAreas) => onChange({ ...picture, hiddenAreas })}
            onUnreadable={() => {
              replace(null);
              onProblem("Use a PNG, JPEG or WebP picture.");
            }}
          />
          <Button variant="secondary" onClick={() => replace(null)}>
            Remove Screenshot
          </Button>
        </div>
      ) : (
        <button
          type="button"
          className="inline-flex min-h-12 items-center gap-3 rounded-lg border border-dashed border-field px-5 py-2.5 font-bold hover:bg-surface"
          onClick={() => input.current?.click()}
        >
          <LuImage aria-hidden className="size-5" />
          Add A Screenshot
        </button>
      )}
      {message && (
        <p role="alert" className="field-error">
          {message}
        </p>
      )}
    </div>
  );
};
