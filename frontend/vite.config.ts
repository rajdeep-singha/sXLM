import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  plugins: [react()],
  server: {
    port: 5173,
    proxy: {
      '/api': {
        target: 'http://localhost:3001',
        changeOrigin: true,
      },
    },
  },
  resolve: {
    alias: {
      '@': '/src',
    },
  },
  build: {
    // The Stellar SDK is a single ~680 kB library in its own chunk; app code stays small.
    chunkSizeWarningLimit: 750,
    rollupOptions: {
      output: {
        // Keep large libraries in their own cached chunks, separate from app code.
        manualChunks: {
          stellar: ['@stellar/stellar-sdk', '@stellar/freighter-api'],
          react: ['react', 'react-dom', 'react-router-dom'],
        },
      },
    },
  },
});
