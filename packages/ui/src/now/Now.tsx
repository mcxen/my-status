import { Image, Text, View } from "nsh";
import { t } from "nsh/i18n";
import { Note } from "../shared/Card";
import { Device } from "../shared/Device";
import type { Application, Media, PlaceMap, PresenceProjection } from "../types";
import { Clock } from "./Clock";
import { Disc } from "./Disc";
import { LoadMeters } from "./LoadMeters";
import { activityLabel, songLabel } from "./labels";
import { PlaceView } from "./PlaceView";

export function Now(props: { presence: PresenceProjection | null; notice: string | null; note: string }) {
	return (
		<View class="gap-2.5">
			<View class="flex-row flex-wrap items-center gap-x-3 gap-y-1">
				<Device kind="mac" />
				<View accessibilityLiveRegion="polite">
					<Note text={props.note} />
				</View>
			</View>
			<If
				when={props.presence}
				else={<Name text={props.notice === null ? t("status.presence.away") : props.notice} />}
			>
				{(presence) => (
					<View class="gap-3">
						<If when={props.notice}>
							{(notice) => <Text class="text-base font-medium text-foreground">{notice()}</Text>}
						</If>
						<If when={presence().application} else={<Name text={t("status.presence.using")} />}>
							{(application) => <Front application={application()} />}
						</If>
						<If when={presence().media}>{(media) => <Song media={media()} />}</If>
						<If when={presence().load}>{(load) => <LoadMeters load={load()} />}</If>
					</View>
				)}
			</If>
		</View>
	);
}

export function NowFigures(props: { map: PlaceMap | null }) {
	return (
		<View class="flex-row flex-wrap items-start gap-x-6 gap-y-4">
			<Clock />
			<If when={props.map}>{(map) => <PlaceView map={map()} />}</If>
		</View>
	);
}

function Name(props: { text: string }) {
	return (
		<Text
			class="text-3xl font-semibold leading-tight tracking-tight text-foreground"
			style={{ numberOfLines: 2 }}
		>
			{props.text}
		</Text>
	);
}

function Front(props: { application: Application }) {
	return (
		<View class="flex-row items-center gap-3.5">
			<If when={props.application.icon}>{(icon) => <Image src={icon().url} class="size-14 shrink-0" />}</If>
			<View class="shrink">
				<Name text={props.application.displayName} />
				<Text class="truncate text-sm text-muted-foreground">{activityLabel(props.application)}</Text>
			</View>
		</View>
	);
}

function Song(props: { media: Media }) {
	return (
		<View class="flex-row items-center gap-2.5">
			<Disc playing={props.media.playback.state === "playing"} />
			<Note text={t(`status.presence.${props.media.playback.state}`)} />
			<Text class="shrink truncate text-sm text-foreground">{songLabel(props.media)}</Text>
		</View>
	);
}
