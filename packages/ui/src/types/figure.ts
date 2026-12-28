export type Tone = "clay" | "sage" | "plum" | "ash";

export type FigureRow = { name: string; tone: Tone | null; values: string[] };

export type FigureGroup = { title: string | null; rows: FigureRow[] };

export type BarPart = { tone: Tone; value: number };

export type BarRow = { name: string; parts: BarPart[]; total: string };

export type Choice<Name extends string> = { name: Name; label: string };
