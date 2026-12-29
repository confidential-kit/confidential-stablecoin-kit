// SPDX-License-Identifier: Apache-2.0
import { useEffect, useState } from 'react';
import { BookOpen, Key, ListBullets, PaperPlaneTilt } from '@phosphor-icons/react';
import { AppShell, GateBadge } from './ui/kit';
import { How } from './views/How';
import { Open } from './views/Open';
import { Payments } from './views/Payments';
import { Send } from './views/Send';

const ROUTES = [
  { href: '#/', label: 'Payments', icon: <ListBullets aria-hidden />, view: Payments },
  { href: '#/send', label: 'Send a payment', icon: <PaperPlaneTilt aria-hidden />, view: Send },
  { href: '#/open', label: 'Open as auditor', icon: <Key aria-hidden />, view: Open },
  { href: '#/how', label: 'How it works', icon: <BookOpen aria-hidden />, view: How },
];

function useHash(): string {
  const [hash, setHash] = useState(() => window.location.hash);
  useEffect(() => {
    const on = () => {
      if (window.location.hash === '#main') return; // the skip link
      setHash(window.location.hash);
      window.scrollTo(0, 0);
    };
    window.addEventListener('hashchange', on);
    return () => window.removeEventListener('hashchange', on);
  }, []);
  return hash;
}

export function App() {
  const hash = useHash();
  const route = ROUTES.find((r) => r.href === hash) ?? ROUTES[0]!;
  const View = route.view;
  return (
    <AppShell
      project={{ name: 'Unseal', code: 'Unseal', family: 'Confidential Stablecoin Kit', href: '#/', mark: <img src="./icon.svg" alt="" className="size-8 shrink-0" /> }}
      gates={
        <>
          <GateBadge kind="demo-only" />
          <GateBadge kind="testnet-only" />
          <GateBadge kind="unaudited" />
          <GateBadge kind="g-zk" description="Amounts hidden from the public; issuer-visible; not zero-knowledge. Gate G-ZK is closed." />
        </>
      }
      nav={ROUTES.map((r) => ({ label: r.label, href: r.href, icon: r.icon, active: r === route }))}
      footer={<span>Amounts hidden from the public; issuer-visible; not zero-knowledge.</span>}
    >
      <View />
    </AppShell>
  );
}
