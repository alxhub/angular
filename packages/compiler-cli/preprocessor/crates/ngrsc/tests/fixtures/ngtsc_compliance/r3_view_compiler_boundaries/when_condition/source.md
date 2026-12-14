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
    "when_condition.ts"
  ],
  "angularCompilerOptions": {}
}
```

# /when_condition.ts
```ts
import {Component} from '@angular/core';

@Component({
  template: `
    @boundary {
      Main Content
    } @error (let err; when err.message === '404') {
      Not Found
    }
  `
})
export class TestComponent {}
```
