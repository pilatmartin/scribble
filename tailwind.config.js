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
          "accent": "#d46e9f",
          "neutral": "#904e9c",
          "base-100": "#fcf1d5",
          "info": "#ffffff",
          "success": "#4ca64c",
          "warning": "#ff9932",
          "error": "#ff4c4c",
        },
      },
    ],
  },
  plugins: [require("daisyui")],
}

