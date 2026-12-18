import release, { getLogger, resolveConfig, resolveEnvCi } from "@semantic-release/core";

const { env, stdout, stderr } = process;
const cwd = process.cwd();
const envCi = resolveEnvCi({ cwd, env });
const context = { cwd, env, envCi, stdout, stderr, logger: getLogger({ stdout, stderr }) };
const dryRun = !envCi.isCi || process.argv.includes("--dry-run");
const { options, plugins } = await resolveConfig(context, { dryRun }, { buildPlugins: true });

if (!process.argv.includes("--check-config") && !envCi.isPr) {
  await release({ context: { ...context, options }, plugins });
}
