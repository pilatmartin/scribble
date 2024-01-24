/** @type {import('tailwindcss').Config} */
module.exports = {
  content: { 
    files: ["*.html", "./src/**/*.rs"],
  },
  theme: {
    extend: {},
  },
  daisyui: {
    themes: [
      {
        mytheme: {
          "primary": "#7cadd3",
          "secondary": "#e0a29e",
          "accent": "#f0f0f0",
          "neutral": "#904e9c",
          "base-100": "#fcf1d5",
          "info": "#60a5fa",
          "success": "#4ade80",
          "warning": "#fb923c",
          "error": "#f87171",
        },
      },
    ],
  },
  plugins: [require("daisyui")],
}