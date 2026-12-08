import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

// https://vite.dev/config/
export default defineConfig({
  devtools: {
    // Remove this `apply` property to enable devtools for build as well
    apply: 'serve',
  },
  plugins: [react(), tailwindcss()],
  server: {
    // Écoute sur toutes les interfaces (0.0.0.0) : nécessaire dans Docker
    // pour que le port publié (5173) atteigne le serveur de dev
    host: true,
  },
})
