export function start(app: App, port: number) {
  const server = app.listen(port);
  process.once("SIGTERM", () => server.close());
}
