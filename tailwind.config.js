import defaultTheme from "tailwindcss/defaultTheme";

const fontSize = {
  "3xl": ["40px", "110%"],
  "2xl": ["32px", "120%"],
  xl: ["24px", "120%"],
  lg: ["20px", "140%"],
  base: ["16px", "140%"],
  sm: ["14px", "140%"],
  xs: "12px",
  "2xs": "10px",
  "3xs": "8px",
};

const fontFamily = ['"Poppins"', ...defaultTheme.fontFamily.mono];
const boxShadow = { sidebar: "0 4px 16px 0 rgba(0,0,0,0.12)" };
const borderRadius = { "2xl": "14px", "3xl": "16px", "5xl": "20pxx" };
const margin = { "7.5xl": "1.75rem" };
const colors = {
  primary: {
    default: "#c89e85",
    light: "#faf5f3",
    "light-hover": "#f7f0ed",
    "light-active": "#eee1d9",
    hover: "#b48e78",
    active: "#a07e6a",
    dark: "#967764",
    "dark-hover": "#785f50",
    "dark-active": "#5a473c",
    darker: "#46372f",
  },
  secondary: {
    default: "#ffb45d",
    light: "#fff8ef",
    "light-hover": "#fff4e7",
    "light-active": "#ffe8cd",
    hover: "#e6a254",
    active: "#cc904a",
    dark: "#bf8746",
    "dark-hover": "#996c38",
    "dark-active": "#73512a",
    darker: "#593f21",
  },
  tertiary: {
    default: "#1a315f",
    light: "#e8eaef",
    "light-hover": "#dde0e7",
    "light-active": "#b8bfcd",
    hover: "#172c56",
    active: "#15274c",
    dark: "#142547",
    "dark-hover": "#101d39",
    "dark-active": "#0c162b",
    darker: "#091121",
  },
  grey: {
    50: "#f6f6f6",
    100: "#eeeeee",
    200: "#e2e2e2",
    400: "#afafaf",
    500: "#757575",
    600: "#545454",
  },
  alert: {
    neutral: "#a0bff8",
    "positive-light": "#e6f4ed",
    positive: "#05944f",
    warning: "#fa9269",
    "negative-light": "#fce8e6",
    negative: "#e11900",
  },
};

/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./src/ui/**/*.rs",
    "./templates/**/*.html",
    "./src/ui/components/icons/*.svg",
    "./assets/*.js",
  ],
  // Toggle dark-mode based on .dark class or data-mode="dark"
  darkMode: ["class", '[data-mode="dark"]'],
  theme: {
    fontSize: fontSize,
    fontFamily: { sans: fontFamily },
    extend: {
      boxShadow: boxShadow,
      borderRadius: borderRadius,
      margin: margin,
      colors: colors,
    },
  },
};
