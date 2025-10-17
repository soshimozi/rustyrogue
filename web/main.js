import init, { wasm_main } from "../pkg/rustyrogue.js";

async function bootstrap() {
  await init();

  wasm_main();
}

bootstrap();