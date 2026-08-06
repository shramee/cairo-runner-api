export function run(code: string): string;
export function test(code: string): string;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;
export default function init(options?: {
  module_or_path: InitInput | Promise<InitInput>;
}): Promise<WebAssembly.Exports>;
