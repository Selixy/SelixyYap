// A socket of Chromium's debugging protocol: send a method, evaluate in the page.
let last = 0;

function settle(waiting, data) {
  const message = JSON.parse(data);
  const pending = waiting.get(message.id);
  if (!pending) return;
  waiting.delete(message.id);
  if (message.error) pending.reject(new Error(message.error.message));
  else pending.resolve(message.result);
}

function request(socket, waiting, method, params) {
  last += 1;
  const id = last;
  socket.send(JSON.stringify({ id, method, params }));
  return new Promise((resolve, reject) => waiting.set(id, { resolve, reject }));
}

async function evaluate(send, expression) {
  const answer = await send("Runtime.evaluate", {
    expression,
    awaitPromise: true,
    returnByValue: true,
  });
  if (answer.exceptionDetails) throw new Error(answer.exceptionDetails.exception.description);
  return answer.result.value;
}

export async function connect(url) {
  const socket = new WebSocket(url);
  const waiting = new Map();
  await new Promise((resolve, reject) => {
    socket.addEventListener("open", resolve);
    socket.addEventListener("error", reject);
  });
  socket.addEventListener("message", (event) => settle(waiting, event.data));
  const send = (method, params = {}) => request(socket, waiting, method, params);
  return {
    send,
    evaluate: (expression) => evaluate(send, expression),
    close: () => socket.close(),
  };
}
