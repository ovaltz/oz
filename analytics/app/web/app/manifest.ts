import type { MetadataRoute } from "next";

// Deixa o OZ Analytics instalável (ícone na tela inicial, tela cheia), no celular e no PC.
export default function manifest(): MetadataRoute.Manifest {
  return {
    name: "OZ Analytics",
    short_name: "OZ Analytics",
    description: "Análise de tráfego e redes sociais para agências.",
    start_url: "/",
    display: "standalone",
    background_color: "#0a0a0a",
    theme_color: "#0a0a0a",
    lang: "pt-BR",
    icons: [{ src: "/icon.svg", sizes: "any", type: "image/svg+xml", purpose: "any" }],
  };
}
