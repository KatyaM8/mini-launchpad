import "dotenv/config";
import express from "express";

const app = express();

app.get("/health", (_request, response) => {
  response.json({ ok: true });
});

app.listen(Number(process.env.PORT ?? 3001));

