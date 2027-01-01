import { expect, test } from "bun:test";
import { renderToStaticMarkup } from "react-dom/server";
import { I18nProvider } from "./i18n.tsx";
import { NoProxyReminder, opensWithoutProxy } from "./no-proxy-reminder.tsx";
import { ProxyStoreContext } from "./proxy-offer.tsx";

test("only a profile that is known to have no proxy counts", () => {
  expect(opensWithoutProxy({ proxy: null })).toBe(true);
  expect(opensWithoutProxy({ proxy: "1.2.3.4:80" })).toBe(false);
  expect(opensWithoutProxy({ proxy: null, proxyError: "bad port" })).toBe(false);
  expect(opensWithoutProxy({ proxy: null, proxyUnknown: true })).toBe(false);
});

test("the reminder offers to buy, to add, to go on and to stay away", () => {
  const render = (names: string[], store = false, add = true) => renderToStaticMarkup(<I18nProvider>
    <ProxyStoreContext.Provider value={store ? () => {} : null}>
      <NoProxyReminder names={names} onContinue={() => {}} onAdd={add ? () => {} : undefined} onClose={() => {}} />
    </ProxyStoreContext.Provider></I18nProvider>);
  const one = render(["P-1"]);
  for (const text of ["P-1 has no proxy", "Continue without proxy", "Add proxy", "show again"]) expect(one).toContain(text);
  expect(one).not.toContain("Buy proxy");
  expect(one).not.toContain("src=open-no-proxy");
  expect(render(["a", "b"])).toContain("2 profiles have no proxy");
  // A view-only profile cannot get a proxy.
  expect(render(["a"], true)).not.toContain("<a ");
  expect(render(["a"], true, false)).not.toContain("Add proxy");
});
