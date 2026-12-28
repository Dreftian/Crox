import { defineConfig } from 'vite'
import react from '@vitejs/plugin-react'

// Relative base so the built site works on GitHub Pages project URLs and as a static download.
export default defineConfig({ base: './', plugins: [react()], build: { outDir: 'dist', assetsDir: 'assets', sourcemap: false } })
