/** @type {import('tailwindcss').Config} */
module.exports = {
  content: { 
    files: ["*.html", "./src/**/*.rs"],
  },
  theme: {
    fontFamily: {
      body: "Just Me Again Down Here"
    },
    extend: {
      boxShadow: {
        "tile": "0 0 10px 0 rgba(0,0,0,0.25)",
      },
      colors: {
        "gold": "#f7b801",
        "silver": "#e0e0e0",
        "bronze": "#b55b07",
        "highlight": "#2883d720",
      },
      screens: {
        "desktop": "1380px",
        "3xl": "1800px",
      },
    },
  },
  daisyui: {
    themes: [
      {
        mytheme: {
          "primary": "#2883d7",
          "secondary": "#f7b801",
          "accent": "#6e2594",
          "neutral": "#904e9c",
          "base-100": "#ffffff",
          "info": "#60a5fa",
          "success": "#4ade80",
          "warning": "#fb923c",
          "error": "#ff5050",
        },
      },
    ],
  },
  plugins: [require("daisyui")],
}