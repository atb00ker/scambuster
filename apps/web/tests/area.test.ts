import { expect, test } from "@rstest/core";
import { areaBetween, middleArea, nudgeArea } from "@web/report/area";

const picture = { width: 200, height: 100 };

test("an area between two corners stays whole and inside the picture", () => {
  const area = areaBetween({ left: -10, top: 20 }, { left: 50.5, top: 80.5 }, picture);
  expect(area).toEqual({ left: 0, top: 20, width: 51, height: 61 });
});

test("a zero-size drag makes no area", () => {
  expect(areaBetween({ left: 10, top: 10 }, { left: 10, top: 10 }, picture)).toBeNull();
});

test("the middle area sits inside the picture", () => {
  const area = middleArea(picture);
  expect(area.left + area.width).toBeLessThanOrEqual(picture.width);
  expect(area.top + area.height).toBeLessThanOrEqual(picture.height);
});

test("an arrow key moves an area and keeps it inside", () => {
  const area = { left: 0, top: 0, width: 20, height: 20 };
  expect(nudgeArea(area, "ArrowLeft", false, picture)).toEqual(area);
  const right = nudgeArea(area, "ArrowRight", false, picture);
  expect(right?.left).toBeGreaterThan(0);
});

test("shift and an arrow key resizes within the picture", () => {
  const area = { left: 180, top: 0, width: 20, height: 20 };
  const wider = nudgeArea(area, "ArrowRight", true, picture);
  expect(wider?.width).toBeLessThanOrEqual(picture.width - area.left);
});

test("a non-arrow key changes nothing", () => {
  expect(nudgeArea({ left: 0, top: 0, width: 10, height: 10 }, "Enter", false, picture)).toBeNull();
});
