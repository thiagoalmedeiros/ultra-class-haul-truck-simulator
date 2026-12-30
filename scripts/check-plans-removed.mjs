import fs from 'node:fs';

if (fs.existsSync('plans')) {
  console.error('plans/ must be removed after completing an implementation');
  process.exit(1);
}

console.log('plans/ absence check passed');
