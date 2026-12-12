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
    "basic.ts"
  ],
  "angularCompilerOptions": {}
}
```

# /basic.ts
```ts
import {Component} from '@angular/core';

@Component({
  template: `
    @boundary {
      Main Content
    } @error {
      Fallback Content
    }
  `
})
export class TestComponent {}
```
