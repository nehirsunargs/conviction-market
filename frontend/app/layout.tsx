import { Providers } from "./providers";
export const metadata = { title: "Conviction Market" };
export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body style={{ margin: 0, fontFamily: "sans-serif", background: "#fafafa" }}>
        <Providers>{children}</Providers>
      </body>
    </html>
  );
}
