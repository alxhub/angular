# /tsconfig.json
```json
{
  "compilerOptions": {
    "target": "es2022",
    "module": "esnext",
    "experimentalDecorators": true,
    "emitDecoratorMetadata": false,
    "moduleResolution": "node"
  },
  "files": [
    "error_declaration.ts"
  ],
  "angularCompilerOptions": {}
}
```

# /error_declaration.ts
```ts
import {Component} from '@angular/core';

@Component({
  template: `
    @boundary {
      Main Content
    } @error (let err) {
      Error: {{err.message}}
    }
  `
})
export class TestComponent {}
```
