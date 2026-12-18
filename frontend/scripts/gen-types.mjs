// Generates src/api/schema.d.ts from ../docs/openapi.json.
// The Phase 1 spec lists enum values as Rust variant names (e.g. "UnderReview"), while the API
// sends snake_case ("under_review"). It also repeats operationIds. Both are corrected here.
import { readFileSync, writeFileSync } from 'node:fs';
import openapiTS, { astToString } from 'openapi-typescript';

const spec = JSON.parse(readFileSync(new URL('../../docs/openapi.json', import.meta.url), 'utf8'));
const snake = (value) => value.replace(/([a-z0-9])([A-Z])/g, '$1_$2').toLowerCase();
for (const schema of Object.values(spec.components.schemas)) {
  if (schema.enum) schema.enum = schema.enum.map(snake);
}
for (const path of Object.values(spec.paths)) {
  for (const operation of Object.values(path)) delete operation.operationId;
}
writeFileSync(new URL('../src/api/schema.d.ts', import.meta.url), astToString(await openapiTS(spec)));
console.log('src/api/schema.d.ts written');
