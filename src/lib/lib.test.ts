import { describe, expect, it } from "vitest";
import { advise, DICT, translate } from "./i18n";
import { LESSONS, press, startStep, type Step } from "./lessons";
import { follow, noteName, PC_KEYS, pcPitch, keyBox } from "./notes";
import type { Tip } from "./types";

const run = (step: Step, pitches: number[]) => pitches.reduce((s, p) => press(step, s, p, true), startStep());

describe("notas y teclado del PC", () => {
  it("nombra en ambos sistemas", () => {
    expect(noteName(60, "solfege")).toBe("Do");
    expect(noteName(66, "letters")).toBe("F♯");
  });
  it("cubre las 25 teclas del MiniLab sin repetir", () => {
    const pitches = Object.keys(PC_KEYS).map((c) => pcPitch(c, 48)!);
    expect(new Set(pitches).size).toBe(pitches.length);
    for (let p = 48; p <= 72; p++) expect(pitches).toContain(p);
    expect(pcPitch("KeyL", 48)).toBeNull();
  });
  it("sigue las teclas fuera del dibujo por octavas", () => {
    expect(follow(48, 25, 72)).toBe(48);
    expect(follow(48, 25, 73)).toBe(60);
    expect(follow(48, 25, 36)).toBe(36);
  });
});

describe("textos", () => {
  it("ambos idiomas tienen las mismas claves y ninguna vacía", () => {
    expect(Object.keys(DICT.en).sort()).toEqual(Object.keys(DICT.es).sort());
    for (const d of Object.values(DICT)) for (const v of Object.values(d)) expect(v.length).toBeGreaterThan(0);
  });
  it("sustituye variables y no oculta errores desconocidos", () => {
    expect(translate("es", "autoNotes", { n: 2 })).toContain("2 nota(s)");
    expect(translate("en", "boom")).toBe("Something failed: boom");
  });
  it("cada consejo dice algo y ofrece una acción en ambos idiomas", () => {
    const tips: Tip[] = [
      { kind: "bar", bar: 3, errors: 2 }, { kind: "timing", offset_ms: -90, bar: 1 },
      { kind: "note", pitch: 67, played: 65, errors: 2, bar: 2 }, { kind: "extra", count: 4 },
      { kind: "speed_up", speed: 90 }, { kind: "try_tempo" }, { kind: "next_grade" },
    ];
    for (const lang of ["es", "en"] as const)
      for (const tip of tips) {
        const a = advise(tip, lang, "solfege", 0.8);
        expect(a.text.length).toBeGreaterThan(10);
        expect(a.action.length).toBeGreaterThan(3);
      }
  });
  it("el consejo de nota nombra compás, nota esperada y tocada", () => {
    const a = advise({ kind: "note", pitch: 67, played: 65, errors: 2, bar: 2 }, "es", "solfege", 1);
    expect(a.text).toContain("Sol");
    expect(a.text).toContain("Fa");
    expect(a.apply).toEqual({ bar: 2 });
  });
  it("nunca propone menos del 50 %", () => {
    expect(advise({ kind: "timing", offset_ms: 100, bar: 1 }, "es", "solfege", 0.55).apply).toEqual({ speed: 0.5 });
  });
});

describe("lecciones", () => {
  it("son bilingües, únicas y caben en 25 teclas", () => {
    expect(new Set(LESSONS.map((l) => l.id)).size).toBe(LESSONS.length);
    for (const l of LESSONS)
      for (const s of l.steps) {
        expect(s.text.es && s.text.en && l.idea.es && l.idea.en).toBeTruthy();
        for (const p of s.pitches) expect(p >= 48 && p <= 72).toBe(true);
      }
  });
  it("una secuencia exige el orden", () => {
    const step: Step = { text: { es: "", en: "" }, kind: "seq", pitches: [60, 62] };
    expect(run(step, [62])).toMatchObject({ index: 0, wrong: true, complete: false });
    expect(run(step, [60, 62]).complete).toBe(true);
  });
  it("un acorde exige las teclas a la vez", () => {
    const step: Step = { text: { es: "", en: "" }, kind: "chord", pitches: [60, 64] };
    let s = press(step, startStep(), 60, true);
    s = press(step, s, 60, false);
    expect(press(step, s, 64, true).complete).toBe(false);
    expect(run(step, [64, 60]).complete).toBe(true);
  });
  it("cualquier octava cuando se pide", () => {
    expect(run(LESSONS[0].steps[0], [72]).complete).toBe(true);
  });
});

describe("keyBox", () => {
  it("places keys like the drawn keyboard", () => {
    expect(keyBox(48, 48, 25)).toEqual({ left: 0, width: 100 / 15 });
    expect(keyBox(49, 48, 25)!.left).toBeCloseTo(0.7 * (100 / 15));
    expect(keyBox(72, 48, 25)!.left).toBeCloseTo(14 * (100 / 15));
    expect(keyBox(47, 48, 25)).toBeNull();
    expect(keyBox(73, 48, 25)).toBeNull();
  });
});
