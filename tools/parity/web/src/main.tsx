import React, { useEffect, useRef, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { ConfigProvider, theme as antdTheme } from 'antd';
import zhCN from 'antd/locale/zh_CN';
import { runProbe } from './probe';

declare global {
  interface Window {
    __parityReady?: boolean;
    __parityError?: string;
    __parityProbe?: () => ReturnType<typeof runProbe>;
  }
}

const demos = import.meta.glob(
  [
    '../../../../.ref/ant-design/components/*/demo/*.tsx',
    '!../../../../.ref/ant-design/components/*/demo/_semantic*.tsx',
    '!../../../../.ref/ant-design/components/*/demo/*debug*.tsx',
  ],
  { eager: false },
);

function findLoader(demoKey: string) {
  const [comp, ...rest] = demoKey.split('/');
  const demoName = rest.join('/');
  const suffix = `/components/${comp}/demo/${demoName}.tsx`;
  for (const [k, loader] of Object.entries(demos)) {
    if (k.replace(/\\/g, '/').endsWith(suffix)) {
      return loader as () => Promise<{ default: React.ComponentType }>;
    }
  }
  return null;
}

const params = new URLSearchParams(window.location.search);
const demoKey = params.get('demo') ?? 'button/basic';
const isDark = params.get('theme') === 'dark';
const isCompact = params.get('compact') === '1';
const iframeHeight = Number(params.get('iframe') || '0');

const HarnessApp: React.FC = () => {
  const [Comp, setComp] = useState<React.ComponentType | null>(null);
  const [err, setErr] = useState<string | null>(null);
  const iframeRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    window.__parityProbe = runProbe;
    window.__parityReady = false;
    const loader = findLoader(demoKey);
    if (!loader) {
      const msg = `Official demo not found: ${demoKey}`;
      window.__parityError = msg;
      setErr(msg);
      window.__parityReady = true;
      return;
    }
    loader()
      .then((mod) => {
        setComp(() => mod.default);
      })
      .catch((e) => {
        const msg = String(e?.stack || e);
        window.__parityError = msg;
        setErr(msg);
        window.__parityReady = true;
      });
  }, []);

  useEffect(() => {
    if (!Comp) return;
    let cancelled = false;
    document.fonts.ready.then(() => {
      requestAnimationFrame(() => {
        requestAnimationFrame(() => {
          if (!cancelled) {
            window.__parityReady = true;
          }
        });
      });
    });
    return () => {
      cancelled = true;
    };
  }, [Comp]);

  const algos = [isDark ? antdTheme.darkAlgorithm : antdTheme.defaultAlgorithm];
  if (isCompact) algos.push(antdTheme.compactAlgorithm);
  const bg = isDark ? '#141414' : '#ffffff';

  return (
    <ConfigProvider
      locale={zhCN}
      getTargetContainer={iframeHeight > 0 ? () => iframeRef.current ?? window : undefined}
      theme={{ algorithm: algos, token: { motion: true } }}
    >
      <section
        id="parity-root"
        className="code-box-demo"
        style={{ background: bg, padding: 24 }}
      >
        {err ? (
          <pre style={{ color: '#ff4d4f', whiteSpace: 'pre-wrap' }}>{err}</pre>
        ) : Comp ? (
          iframeHeight > 0 ? (
            <div id="parity-iframe-box" ref={iframeRef} style={{ height: iframeHeight }}>
              <Comp />
            </div>
          ) : (
            <Comp />
          )
        ) : null}
      </section>
    </ConfigProvider>
  );
};

createRoot(document.getElementById('root')!).render(<HarnessApp />);
