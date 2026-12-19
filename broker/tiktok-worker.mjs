export default {
  async fetch(request, env) {
    if (request.method !== "POST") return new Response(null, { status: 405 });
    if (!env.TIKTOK_CLIENT_KEY || !env.TIKTOK_CLIENT_SECRET || !env.PAIRING_KEY || env.PAIRING_KEY.length < 24)
      return new Response(null, { status: 503 });
    if (request.headers.get("Authorization") !== "Bearer " + env.PAIRING_KEY)
      return new Response(null, { status: 401 });
    let input;
    try { input = JSON.parse(await request.text()); }
    catch { return new Response(null, { status: 400 }); }
    if (typeof input?.code !== "string" || input.code.length > 4096 ||
        typeof input.code_verifier !== "string" || !/^[A-Za-z0-9_-]{43}$/.test(input.code_verifier) ||
        typeof input.redirect_uri !== "string" || !/^http:\/\/127\.0\.0\.1:[0-9]{1,5}\/callback\/$/.test(input.redirect_uri))
      return new Response(null, { status: 400 });
    const response = await fetch("https://open.tiktokapis.com/v2/oauth/token/", {
      method: "POST",
      redirect: "error",
      headers: { "Content-Type": "application/x-www-form-urlencoded" },
      body: new URLSearchParams({
        client_key: env.TIKTOK_CLIENT_KEY,
        client_secret: env.TIKTOK_CLIENT_SECRET,
        grant_type: "authorization_code",
        code: input.code, code_verifier: input.code_verifier, redirect_uri: input.redirect_uri,
      }),
    });
    const data = await response.json();
    if (!response.ok || typeof data.access_token !== "string")
      return new Response(null, { status: response.ok ? 502 : response.status });
    return Response.json({ access_token: data.access_token, scope: data.scope }, {
      headers: { "Cache-Control": "no-store" },
    });
  },
};
