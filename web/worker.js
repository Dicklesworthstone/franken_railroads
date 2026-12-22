/** Serves the static site over HTTPS at the apex name. Everything else is a file in out/. */
export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    const www = url.hostname.startsWith("www.");
    if (www || url.protocol === "http:") {
      if (www) url.hostname = url.hostname.slice(4);
      url.protocol = "https:";
      return Response.redirect(url.href, 308);
    }
    return env.ASSETS.fetch(request);
  },
};
