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
    "nested.ts"
  ],
  "angularCompilerOptions": {}
}
```

# /nested.ts
```ts
import {Component} from '@angular/core';

@Component({
  template: `
    @boundary {
      Outer Main
      @boundary {
        Inner Main
      } @error {
        Inner Fallback
      }
    } @error {
      Outer Fallback
    }
  `
})
export class TestComponent {}
```
