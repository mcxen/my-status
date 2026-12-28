import { locale } from "nsh";
import { durationLabel, type HealthRecord } from "my-status-ui";
import type { MeasureGroup } from "../types";

const quantity =
	(name: string) =>
	({ quantities }: HealthRecord): number | null => {
		const statistics = quantities[`HKQuantityTypeIdentifier${name}`];
		if (statistics === undefined) return null;
		return "sum" in statistics ? statistics.sum : statistics.average;
	};

const minutesOf =
	(type: string, values: number[]) =>
	({ categories }: HealthRecord): number | null => {
		const totals = categories[type];
		if (totals === undefined) return null;
		const known = totals.filter(({ value }) => values.includes(value));
		return known.length === 0 ? null : known.reduce((sum, { minutes }) => sum + minutes, 0);
	};

const sleep = (values: number[]) => minutesOf("HKCategoryTypeIdentifierSleepAnalysis", values);

const workout = (activity: number) => minutesOf("HKWorkoutTypeIdentifier", [activity]);

function stoodHours({ categories }: HealthRecord): number | null {
	const hours = categories.HKCategoryTypeIdentifierAppleStandHour;
	if (hours === undefined) return null;
	return hours.filter(({ value }) => value === 0).reduce((sum, { count }) => sum + count, 0);
}

const duration = (minutes: number) => durationLabel(Math.round(minutes));

const amount = (digits: number, scale: number, unit: string) => (value: number) =>
	(value * scale).toLocaleString(locale(), { minimumFractionDigits: digits, maximumFractionDigits: digits }) +
	unit;

export const measureGroups: MeasureGroup[] = [
	{
		name: "activity",
		measures: [
			{ name: "steps", read: quantity("StepCount"), label: amount(0, 1, "") },
			{
				name: "walkingDistance",
				read: quantity("DistanceWalkingRunning"),
				label: amount(1, 0.001, " km"),
			},
			{ name: "cyclingDistance", read: quantity("DistanceCycling"), label: amount(1, 0.001, " km") },
			{ name: "flights", read: quantity("FlightsClimbed"), label: amount(0, 1, "") },
			{ name: "activeEnergy", read: quantity("ActiveEnergyBurned"), label: amount(0, 1, " kcal") },
			{ name: "restingEnergy", read: quantity("BasalEnergyBurned"), label: amount(0, 1, " kcal") },
			{ name: "exercise", read: quantity("AppleExerciseTime"), label: duration },
			{ name: "standMinutes", read: quantity("AppleStandTime"), label: duration },
			{ name: "standHours", read: stoodHours, label: amount(0, 1, "") },
			{ name: "daylight", read: quantity("TimeInDaylight"), label: duration },
			{ name: "effort", read: quantity("PhysicalEffort"), label: amount(1, 1, "") },
		],
	},
	{
		name: "heart",
		measures: [
			{ name: "heartRate", read: quantity("HeartRate"), label: amount(0, 1, "") },
			{ name: "restingHeartRate", read: quantity("RestingHeartRate"), label: amount(0, 1, "") },
			{ name: "walkingHeartRate", read: quantity("WalkingHeartRateAverage"), label: amount(0, 1, "") },
			{
				name: "heartRateVariability",
				read: quantity("HeartRateVariabilitySDNN"),
				label: amount(0, 1, " ms"),
			},
			{ name: "vo2Max", read: quantity("VO2Max"), label: amount(1, 1, "") },
			{ name: "oxygen", read: quantity("OxygenSaturation"), label: amount(1, 100, "%") },
		],
	},
	{
		name: "sleep",
		measures: [
			{ name: "asleep", read: sleep([1, 3, 4, 5]), label: duration },
			{ name: "core", read: sleep([3]), label: duration },
			{ name: "deep", read: sleep([4]), label: duration },
			{ name: "rem", read: sleep([5]), label: duration },
			{ name: "awake", read: sleep([2]), label: duration },
			{ name: "respiratoryRate", read: quantity("RespiratoryRate"), label: amount(1, 1, "") },
			{
				name: "breathingDisturbances",
				read: quantity("AppleSleepingBreathingDisturbances"),
				label: amount(1, 1, ""),
			},
			{
				name: "wristTemperature",
				read: quantity("AppleSleepingWristTemperature"),
				label: amount(1, 1, " °C"),
			},
		],
	},
	{
		name: "walking",
		measures: [
			{ name: "walkingSpeed", read: quantity("WalkingSpeed"), label: amount(1, 3.6, " km/h") },
			{ name: "stepLength", read: quantity("WalkingStepLength"), label: amount(0, 100, " cm") },
			{
				name: "doubleSupport",
				read: quantity("WalkingDoubleSupportPercentage"),
				label: amount(1, 100, "%"),
			},
			{ name: "asymmetry", read: quantity("WalkingAsymmetryPercentage"), label: amount(1, 100, "%") },
			{ name: "steadiness", read: quantity("AppleWalkingSteadiness"), label: amount(0, 100, "%") },
			{ name: "stairsUp", read: quantity("StairAscentSpeed"), label: amount(2, 1, " m/s") },
			{ name: "stairsDown", read: quantity("StairDescentSpeed"), label: amount(2, 1, " m/s") },
			{ name: "sixMinuteWalk", read: quantity("SixMinuteWalkTestDistance"), label: amount(0, 1, " m") },
		],
	},
	{
		name: "workouts",
		measures: [
			{ name: "walkingWorkout", read: workout(52), label: duration },
			{ name: "cyclingWorkout", read: workout(13), label: duration },
			{ name: "runningWorkout", read: workout(37), label: duration },
			{ name: "workoutEffort", read: quantity("EstimatedWorkoutEffortScore"), label: amount(1, 1, "") },
		],
	},
	{
		name: "sound",
		measures: [
			{ name: "environmentSound", read: quantity("EnvironmentalAudioExposure"), label: amount(0, 1, " dB") },
			{ name: "headphoneSound", read: quantity("HeadphoneAudioExposure"), label: amount(0, 1, " dB") },
			{
				name: "soundReduction",
				read: quantity("EnvironmentalSoundReduction"),
				label: amount(0, 1, " dB"),
			},
		],
	},
	{
		name: "body",
		measures: [{ name: "weight", read: quantity("BodyMass"), label: amount(1, 1, " kg") }],
	},
];
