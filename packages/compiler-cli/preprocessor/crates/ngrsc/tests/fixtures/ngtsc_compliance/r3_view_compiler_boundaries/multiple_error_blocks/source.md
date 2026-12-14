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
    "multiple_error_blocks.ts"
  ],
  "angularCompilerOptions": {}
}
```

# /multiple_error_blocks.ts
```ts
import {Component} from '@angular/core';

@Component({
  template: `
    @boundary {
      Main Content
    } @error (let err; when err.message === '404') {
      Not Found
    } @error (let err) {
      Generic Error
    }
  `
})
export class TestComponent {}
```
