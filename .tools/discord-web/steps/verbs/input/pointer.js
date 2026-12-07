// click X Y, rclick X Y, move X Y: the pointer, in page coordinates.
const PRESS = ["mouseMoved", "mousePressed", "mouseReleased"];

function point(text) {
  const [x, y] = text.split(" ").map(Number);
  return { x, y };
}

async function press(send, text, button) {
  for (const type of PRESS) {
    await send("Input.dispatchMouseEvent", {
      type,
      ...point(text),
      button,
      clickCount: 1,
    });
  }
}

export async function click({ send }, text) {
  await press(send, text, "left");
}

export async function rclick({ send }, text) {
  await press(send, text, "right");
}

export async function move({ send }, text) {
  await send("Input.dispatchMouseEvent", {
    type: "mouseMoved",
    ...point(text),
  });
}
