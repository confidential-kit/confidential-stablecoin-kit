// SPDX-License-Identifier: Apache-2.0
// "Read from testnet": compares the recorded payment events with the public RPC.
import { useEffect, useRef, useState } from 'react';
import type { Accepted } from '../model/data';
import { readFromTestnet, type LiveResult } from '../model/live';
import { run } from '../run';
import { Button, ProvenanceChip, formatLedger, type Provenance } from '../ui/kit';

/** `of`: how many payments were compared; `session`: some of them were made through this page. */
export type LiveState = { state: 'idle' } | { state: 'reading' } | { state: 'failed'; message: string } | (LiveResult & { of: number; session: boolean });
interface Live {
  state: LiveState;
  read: () => void;
}

export function useLive(accepted: Accepted[]): Live {
  const [state, setState] = useState<LiveState>({ state: 'idle' });
  const abort = useRef<AbortController | null>(null);
  useEffect(() => () => abort.current?.abort(), []);
  const read = () => {
    abort.current?.abort();
    const mine = new AbortController();
    abort.current = mine;
    setState({ state: 'reading' });
    readFromTestnet(run.contract, accepted, AbortSignal.any([mine.signal, AbortSignal.timeout(15_000)])).then(
      (r) => {
        if (!mine.signal.aborted) setState({ ...r, of: accepted.length, session: accepted.some((p) => p.session) });
      },
      (e: unknown) => {
        if (!mine.signal.aborted) setState({ state: 'failed', message: e instanceof Error ? e.message : 'The testnet RPC did not answer.' });
      },
    );
  };
  return { state, read };
}

export function LiveButton({ live }: { live: Live }) {
  const reading = live.state.state === 'reading';
  return (
    <Button onClick={live.read} disabled={reading}>
      {reading ? 'Reading' : 'Read from testnet'}
    </Button>
  );
}

/** Only for a read that this page made and that matched. */
const liveProvenance = (s: LiveState): Provenance | null =>
  s.state === 'match' ? { kind: 'live', ledger: s.latestLedger, date: s.at, note: s.session ? 'Raw event bytes compared with the recording and with this session. Amounts come from the recording and from this session, not from testnet.' : 'Raw event bytes compared with the recording. Amounts still come from the recording.' } : null;

export function liveText(s: LiveState): string | null {
  switch (s.state) {
    case 'idle':
    case 'reading':
      return null;
    case 'match':
      return `The events of all ${s.of} accepted payments are on testnet, and their bytes match the recording${s.session ? ' and this session' : ''}. Refused payments leave no event.`;
    case 'differs':
      return `At ledger ${formatLedger(s.latestLedger)}, ${s.differing.length} of ${s.of} payment events on testnet are missing or differ from ${s.session ? 'this list' : 'the recording'}. The list ${s.session ? 'did not change' : 'still shows the recording'}.`;
    case 'gone':
      return 'The testnet RPC no longer keeps events this old. The list still shows the recording; each transaction link opens the explorer.';
    case 'failed':
      return `Testnet could not be read. ${s.message} The list still shows the recording.`;
  }
}

export function LiveNote({ state }: { state: LiveState }) {
  const text = liveText(state);
  const chip = liveProvenance(state);
  return (
    <div role="status">
      {text && (
        <div className="flex flex-col gap-2 border-t border-line px-4 py-2.5 lg:flex-row lg:items-center lg:justify-between lg:gap-6">
          <p className="text-sm text-ink-2">{text}</p>
          {chip && (
            <div className="shrink-0">
              <ProvenanceChip {...chip} />
            </div>
          )}
        </div>
      )}
    </div>
  );
}
