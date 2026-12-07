// In a page of the web client's origin: stores the account's token where the
// client reads it at its start.
export function storeToken(token, origin) {
  if (location.origin !== origin) return false;
  localStorage.setItem("token", JSON.stringify(token));
  return true;
}
