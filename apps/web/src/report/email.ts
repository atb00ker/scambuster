export type Email = { subject: string; text: string };

/** Mail programs cut or refuse longer addresses. */
const ADDRESS_MAX = 1900;

/** A `mailto:` address. A report that is too long for one is left out, to be pasted instead. */
export function emailAddress(recipient: string, email?: Email): string {
  if (!email) return `mailto:${recipient}`;
  const subject = `mailto:${recipient}?subject=${encodeURIComponent(email.subject)}`;
  const text = email.text.replaceAll("\n", "\r\n");
  const whole = `${subject}&body=${encodeURIComponent(text)}`;
  return whole.length <= ADDRESS_MAX ? whole : subject;
}
