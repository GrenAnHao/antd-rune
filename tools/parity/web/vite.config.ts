import path from 'node:path';
import { fileURLToPath } from 'node:url';
import react from '@vitejs/plugin-react';
import { defineConfig, type Plugin } from 'vite';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '../../..');
const HARNESS_ANCHOR = path.resolve(__dirname, 'src/main.tsx');

/**
 * Resolves bare npm package imports inside `.ref/ant-design/components/<c>/demo/*.tsx`
 * from `tools/parity/web/node_modules` even though `.ref/` sits outside `tools/parity/web/`.
 */
function resolveRefDepsPlugin(): Plugin {
  return {
    name: 'resolve-ref-demo-deps',
    enforce: 'pre',
    async resolveId(source, importer, options) {
      if (!importer) return null;
      const normalized = importer.replace(/\\/g, '/');
      if (!normalized.includes('/.ref/ant-design/')) return null;

      if (normalized.endsWith('.tsx') && source.includes('.dumi/')) {
        return path.resolve(__dirname, 'src/dumi_stub.ts');
      }
      if (!source.startsWith('.') && !source.startsWith('/') && !source.startsWith('\0')) {
        const resolved = await this.resolve(source, HARNESS_ANCHOR, { ...options, skipSelf: true });
        if (resolved) return resolved;
      }
      return null;
    },
  };
}

export default defineConfig({
  plugins: [resolveRefDepsPlugin(), react()],
  resolve: {
    alias: {
      react: path.resolve(__dirname, 'node_modules/react'),
      'react-dom': path.resolve(__dirname, 'node_modules/react-dom'),
      antd: path.resolve(__dirname, 'node_modules/antd'),
    },
  },
  server: {
    fs: {
      allow: [REPO_ROOT],
    },
  },
  optimizeDeps: {
    include: [
      'react',
      'react-dom',
      'react-dom/client',
      'antd',
      '@ant-design/icons',
      'antd-style',
      'dayjs',
    ],
  },
  build: {
    target: 'esnext',
  },
});
