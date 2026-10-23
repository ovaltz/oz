// Telas de entrada (sem o menu da agência).
export default function LayoutEntrada({ children }: { children: React.ReactNode }) {
  return (
    <main className="entrada">
      <div className="entrada-marca">
        <span className="marca-icone">
          <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="#0a0a0a" strokeWidth="2.4" aria-hidden="true">
            <path d="M4 20V12M10 20V6M16 20v-9M22 20H2" />
          </svg>
        </span>
        oz analytics
      </div>
      {children}
    </main>
  );
}
