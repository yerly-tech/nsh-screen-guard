import { mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { ScreenGuard, useScreenGuard } from "nsh-screen-guard";

function Guarded(props: { onCapture: () => void }) {
  useScreenGuard({ onCapture: props.onCapture });
  return (
    <ScreenGuard>
      <Text>guarded</Text>
    </ScreenGuard>
  );
}

function Edges() {
  const mounted = signal(true);
  const captures = signal(0);
  return (
    <View class="flex-1 gap-2 p-4">
      <Text>{`captures: ${captures()}`}</Text>
      {mounted() ? (
        <Guarded onCapture={() => captures.update((count) => count + 1)} />
      ) : null}
      <View role="button" onPress={() => mounted.update((on) => !on)}>
        <Text>{mounted() ? "Unmount guarded" : "Mount guarded"}</Text>
      </View>
    </View>
  );
}

mount(() => <Window id="main">{Edges}</Window>);
