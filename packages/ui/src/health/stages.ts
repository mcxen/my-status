import { meanOf } from "../shared/format";
import type { SleepNight, SleepStage, StageShare } from "../types";

const stages: SleepStage[] = ["asleepDeep", "asleepCore", "asleepREM", "asleepUnspecified", "awake"];

const minutesOf = ({ spans }: SleepNight, stage: SleepStage) =>
	spans.filter((span) => span.stage === stage).reduce((sum, { minutes }) => sum + minutes, 0);

export function stageShares(nights: SleepNight[]): StageShare[] {
	return stages
		.map((stage) => ({
			stage,
			minutes: Math.round(Number(meanOf(nights.map((night) => minutesOf(night, stage))))),
		}))
		.filter(({ stage, minutes }) => stage !== "asleepUnspecified" || minutes > 0);
}

export const asleepMinutes = (shares: StageShare[]) =>
	shares.filter(({ stage }) => stage !== "awake").reduce((sum, { minutes }) => sum + minutes, 0);

export const wholeMinutes = ({ spans }: SleepNight) => spans.reduce((sum, { minutes }) => sum + minutes, 0);
