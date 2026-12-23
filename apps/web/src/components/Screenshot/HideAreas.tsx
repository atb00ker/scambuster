import type { HiddenAreaDto } from "@scambuster/contracts";
import Button from "@web/components/Button/Button";
import { areaBetween, middleArea, nudgeArea, type Point, type Size } from "@web/report/area";
import type { Picture } from "@web/report/draft";
import { type CSSProperties, type FC, type PointerEvent, useState } from "react";

type HideAreasProps = {
  picture: Picture;
  onChange: (hiddenAreas: HiddenAreaDto[]) => void;
  /** The browser cannot show the file. */
  onUnreadable: () => void;
};

function place(area: HiddenAreaDto, size: Size): CSSProperties {
  return {
    left: `${(area.left / size.width) * 100}%`,
    top: `${(area.top / size.height) * 100}%`,
    width: `${(area.width / size.width) * 100}%`,
    height: `${(area.height / size.height) * 100}%`,
  };
}

/** Lets the person draw black areas on their screenshot, by finger, mouse or keyboard. */
export const HideAreas: FC<HideAreasProps> = ({ picture, onChange, onUnreadable }) => {
  const { hiddenAreas, url } = picture;
  const [size, setSize] = useState<Size | null>(null);
  const [drawing, setDrawing] = useState<{ from: Point; to: Point } | null>(null);
  const drawn = drawing && size && areaBetween(drawing.from, drawing.to, size);

  const point = (event: PointerEvent, shown: Size): Point => {
    const bounds = event.currentTarget.getBoundingClientRect();
    return {
      left: ((event.clientX - bounds.left) / bounds.width) * shown.width,
      top: ((event.clientY - bounds.top) / bounds.height) * shown.height,
    };
  };

  return (
    <div>
      {/* biome-ignore lint/a11y/useSemanticElements: a fieldset cannot position the image and its overlaid areas. */}
      <div
        role="group"
        aria-label="Screenshot with hidden areas"
        className="relative mx-auto w-fit cursor-crosshair touch-none overflow-hidden rounded-lg border border-field select-none"
        onPointerDown={(event) => {
          if (!size || !event.isPrimary || event.button !== 0) return;
          event.currentTarget.setPointerCapture(event.pointerId);
          const start = point(event, size);
          setDrawing({ from: start, to: start });
        }}
        onPointerMove={(event) => {
          if (drawing && size) setDrawing({ from: drawing.from, to: point(event, size) });
        }}
        onPointerUp={() => {
          // A tap without a drag draws nothing.
          if (drawn && size && Math.min(drawn.width, drawn.height) > size.width / 100) {
            onChange([...hiddenAreas, drawn]);
          }
          setDrawing(null);
        }}
        onPointerCancel={() => setDrawing(null)}
      >
        <img
          src={url}
          alt="Your screenshot"
          draggable={false}
          className="block max-h-[60vh] max-w-full"
          onLoad={({ currentTarget }) =>
            setSize({ width: currentTarget.naturalWidth, height: currentTarget.naturalHeight })
          }
          onError={onUnreadable}
        />
        {size &&
          hiddenAreas.map((area, index) => (
            <button
              // biome-ignore lint/suspicious/noArrayIndexKey: an area has no identity but its place in the list, and a changing key would drop the focus while it moves.
              key={index}
              type="button"
              aria-label={`Hidden area ${index + 1}. Arrow keys move it, Shift and arrow keys resize it, Delete removes it.`}
              className="absolute cursor-crosshair bg-black outline-offset-0"
              style={place(area, size)}
              onKeyDown={(event) => {
                if (event.key === "Delete" || event.key === "Backspace") {
                  event.preventDefault();
                  onChange(hiddenAreas.filter((_, other) => other !== index));
                  return;
                }
                const moved = nudgeArea(area, event.key, event.shiftKey, size);
                if (!moved) return;
                event.preventDefault();
                onChange(hiddenAreas.map((other, at) => (at === index ? moved : other)));
              }}
            />
          ))}
        {drawn && size && (
          <div className="pointer-events-none absolute bg-black/70" style={place(drawn, size)} />
        )}
      </div>
      <div className="mt-4 flex flex-wrap items-center gap-3">
        <Button
          variant="secondary"
          disabled={!size}
          onClick={() => size && onChange([...hiddenAreas, middleArea(size)])}
        >
          Add An Area
        </Button>
        <Button
          variant="secondary"
          disabled={hiddenAreas.length === 0}
          onClick={() => onChange(hiddenAreas.slice(0, -1))}
        >
          Undo
        </Button>
        <p role="status" className="text-muted">
          {hiddenAreas.length === 1 ? "1 area hidden" : `${hiddenAreas.length} areas hidden`}
        </p>
      </div>
    </div>
  );
};
