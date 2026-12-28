import { mount } from "svelte";
import "@fontsource-variable/schibsted-grotesk";
import "./app.css";
import App from "./App.svelte";

mount(App, { target: document.getElementById("app")! });
