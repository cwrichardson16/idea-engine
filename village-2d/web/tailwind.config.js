/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        parchment: "#f3e6c8",
        ink: "#2c2416",
        moss: "#1a2420",
        fern: "#3d5c45",
      },
      fontFamily: {
        serif: ["Palatino Linotype", "Palatino", "Iowan Old Style", "Georgia", "serif"],
      },
    },
  },
  plugins: [],
};
