import { mount, signal, Text } from "nsh";
import { refreshEvery } from "my-status-ui";

mount(() => {
	const count = signal(0);
	refreshEvery(60_000, () => count.set(count() + 1));
	return <Text>{String(count())}</Text>;
});
