// key NAME, ctrlkey LETTER, typetext TEXT: the keyboard.
import { time } from "#common";

const VIRTUAL_KEYS = {
  Escape: 27,
  Enter: 13,
  Tab: 9,
  ArrowDown: 40,
  ArrowUp: 38,
};
const CTRL = 2;
const TYPE_DELAY_MS = 120;

async function stroke(send, options) {
  await send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...options });
  await send("Input.dispatchKeyEvent", { type: "keyUp", ...options });
}

export async function key({ send }, name) {
  await stroke(send, {
    key: name,
    code: name,
    windowsVirtualKeyCode: VIRTUAL_KEYS[name] || 0,
  });
}

export async function ctrlkey({ send }, letter) {
  await stroke(send, {
    modifiers: CTRL,
    key: letter,
    code: `Key${letter.toUpperCase()}`,
    windowsVirtualKeyCode: letter.toUpperCase().charCodeAt(0),
  });
}

export async function typetext({ send }, text) {
  for (const character of [...text]) {
    await send("Input.dispatchKeyEvent", {
      type: "keyDown",
      text: character,
      key: character,
      unmodifiedText: character,
    });
    await send("Input.dispatchKeyEvent", { type: "keyUp", key: character });
    await time.sleep(TYPE_DELAY_MS);
  }
}
