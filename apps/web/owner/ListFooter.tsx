import { Text, View } from "nsh";
import { Button } from "nsh/base";
import { t } from "nsh/i18n";
import { Icon } from "my-status-ui";
import { focusClass } from "../shell/navigation";

const button = `h-11 grow flex-row items-center justify-center gap-1.5 hover:bg-hover ${focusClass}`;

export function ListFooter(props: {
	left: number;
	expanded: boolean;
	onMore: () => void;
	onLess: () => void;
}) {
	return (
		<View class="-mx-5 -mb-5 flex-row overflow-hidden rounded-b-[14px] border-t border-border md:-mx-6 md:-mb-6">
			<If when={props.left > 0}>
				<Button onPress={props.onMore} class={button}>
					<Text class="text-[13px] text-muted-foreground">{t("owner.more", { count: props.left })}</Text>
					<Icon name="more" color="muted-foreground" />
				</Button>
			</If>
			<If when={props.expanded}>
				<Button onPress={props.onLess} class={button}>
					<Text class="text-[13px] text-muted-foreground">{t("owner.less")}</Text>
					<Icon name="less" color="muted-foreground" />
				</Button>
			</If>
		</View>
	);
}
