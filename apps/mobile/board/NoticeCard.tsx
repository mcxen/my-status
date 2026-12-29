import { signal, Text, View } from "nsh";
import { Button, Input } from "nsh/base";
import { t } from "nsh/i18n";
import { Card, Choices, IconButton, type Notice, Note, timeLabel } from "my-status-ui";
import type { NoticeSpan, Preset } from "../types";

const HOUR = 3_600_000;
const LONGEST = 60;

const presets: Preset[] = ["eating", "out", "studying", "resting"];
const spans: NoticeSpan[] = ["hour", "today", "always"];

function endOf(span: NoticeSpan): number | null {
	if (span === "always") return null;
	return span === "hour" ? Date.now() + HOUR : new Date().setHours(24, 0, 0, 0);
}

export function NoticeCard(props: { notice: Notice | null; onChange: (notice: Notice | null) => void }) {
	return (
		<Card icon="user" title={t("notice.title")} aside={null}>
			<If when={props.notice} else={<Editor onPublish={props.onChange} />}>
				{(notice) => (
					<View class="flex-row items-center gap-3">
						<View class="flex-1 gap-1">
							<Text class="text-[22px] font-semibold leading-tight text-foreground">{notice().text}</Text>
							<Note text={untilLabel(notice().until)} />
						</View>
						<IconButton icon="close" label={t("notice.remove")} onPress={() => props.onChange(null)} />
					</View>
				)}
			</If>
		</Card>
	);
}

const untilLabel = (until: number | null) =>
	until === null ? t("notice.until_removed") : t("notice.until", { time: timeLabel(until) });

function Editor(props: { onPublish: (notice: Notice) => void }) {
	const text = signal("");
	const span = signal<NoticeSpan>("hour");
	const publish = (words: string) => {
		const trimmed = words.trim();
		if (trimmed !== "") props.onPublish({ text: trimmed, until: endOf(span()) });
	};
	return (
		<View class="gap-3">
			<View class="h-11 flex-row items-center rounded-lg border border-input pl-3 pr-1 focus-within:border-ring">
				<Input
					value={text()}
					onChange={({ value }) => text.set(value)}
					onSubmit={() => publish(text())}
					placeholder={t("notice.placeholder")}
					accessibilityLabel={t("notice.title")}
					maxLength={LONGEST}
					returnKeyType="done"
					class="flex-1 text-base text-foreground placeholder:text-muted-foreground"
				/>
				<If when={text().trim() !== ""}>
					<IconButton icon="check" label={t("notice.publish")} onPress={() => publish(text())} />
				</If>
			</View>
			<View class="flex-row gap-2">
				<Each of={presets}>
					{(preset) => (
						<Button
							onPress={() => publish(t(`notice.preset.${preset()}`))}
							class="h-11 flex-1 items-center justify-center rounded-lg bg-muted active:opacity-70"
						>
							<Text class="text-sm font-medium text-foreground">{t(`notice.preset.${preset()}`)}</Text>
						</Button>
					)}
				</Each>
			</View>
			<Choices
				label={t("notice.span")}
				choices={spans.map((name) => ({ name, label: t(`notice.span.${name}`) }))}
				chosen={span()}
				onChange={(chosen) => span.set(chosen)}
			/>
		</View>
	);
}
