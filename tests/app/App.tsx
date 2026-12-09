import { mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { ScreenGuard, useScreenGuard } from "nsh-screen-guard";

// Two guards: the hook, and the wrapper around the secret.
function Secret() {
  useScreenGuard();
  return (
    <ScreenGuard>
      <Text>secret</Text>
    </ScreenGuard>
  );
}

function App() {
  const showSecret = signal(true);
  const nested = signal(false);
  const captures = signal(0);
  const { captured } = useScreenGuard({
    onCapture: () => captures.update((count) => count + 1),
  });
  return (
    <View class="flex-1 gap-2 p-4">
      <Text>{captured() ? "captured" : "not captured"}</Text>
      <Text>{`captures: ${captures()}`}</Text>
      {showSecret() ? <Secret /> : null}
      {nested() ? (
        <ScreenGuard>
          <Text>nested</Text>
        </ScreenGuard>
      ) : null}
      <View role="button" onPress={() => showSecret.update((on) => !on)}>
        <Text>{showSecret() ? "Hide secret" : "Show secret"}</Text>
      </View>
      <View role="button" onPress={() => nested.update((on) => !on)}>
        <Text>{nested() ? "Remove nested" : "Add nested"}</Text>
      </View>
    </View>
  );
}

mount(() => <Window id="main">{App}</Window>);
