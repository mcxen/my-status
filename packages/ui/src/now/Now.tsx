import { Image, Text, View } from "nsh";
import { t } from "nsh/i18n";
import { Note } from "../shared/Card";
import { Device } from "../shared/Device";
import type { Media, PresenceProjection } from "../types";
import { Disc } from "./Disc";
import { LoadMeters } from "./LoadMeters";
import { activityLabel, songLabel } from "./labels";

export function Now(props: { presence: PresenceProjection | null; notice: string | null; note: string }) {
	const application = () => (props.presence === null ? null : props.presence.application);
	const name = () => {
		const front = application();
		if (front !== null) return front.displayName;
		if (props.presence !== null) return t("status.presence.using");
		return props.notice === null ? t("status.presence.away") : props.notice;
	};
	return (
		<View class="gap-4 lg:flex-row lg:items-center lg:gap-6">
			<View class="flex-row items-center gap-3.5 lg:shrink lg:grow">
				<If when={application()}>
					{(front) => (
						<If when={front().icon}>
							{(icon) => <Image src={icon().url} accessibilityElementsHidden class="size-14 shrink-0" />}
						</If>
					)}
				</If>
				<View class="shrink gap-1">
					<View class="flex-row flex-wrap items-center gap-x-3 gap-y-1">
						<Text
							role="header"
							accessibilityLevel={1}
							class="text-2xl font-semibold leading-tight tracking-tight text-foreground"
							style={{ numberOfLines: 2 }}
						>
							{name()}
						</Text>
						<If when={props.presence === null ? null : props.notice}>
							{(notice) => (
								<Text class="shrink rounded-full bg-muted px-2.5 py-0.5 text-sm text-foreground">
									{notice()}
								</Text>
							)}
						</If>
					</View>
					<View class="flex-row flex-wrap items-center gap-x-3 gap-y-1">
						<If when={application()}>{(front) => <Note text={activityLabel(front())} />}</If>
						<Device kind="mac" />
						<View accessibilityLiveRegion="polite">
							<Note text={props.note} />
						</View>
					</View>
				</View>
			</View>
			<If when={props.presence}>
				{(presence) => (
					<>
						<If when={presence().media}>{(media) => <Song media={media()} />}</If>
						<If when={presence().load}>{(load) => <LoadMeters load={load()} />}</If>
					</>
				)}
			</If>
		</View>
	);
}

function Song(props: { media: Media }) {
	return (
		<View class="flex-row items-center gap-2.5 lg:max-w-36 lg:shrink">
			<Disc playing={props.media.playback.state === "playing"} />
			<View class="shrink">
				<Note text={t(`status.presence.${props.media.playback.state}`)} />
				<Text class="truncate text-sm text-foreground">{songLabel(props.media)}</Text>
			</View>
		</View>
	);
}
