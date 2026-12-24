/** A Markdown file, bundled as its text (wrangler.mcp.toml's rules, vitest.config.ts's plugin). */
declare module "*.md" {
  const text: string;
  export default text;
}
