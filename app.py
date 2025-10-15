from flask import Flask, request, jsonify
import subprocess

app = Flask(__name__)
DATA_FILE = "/app/data/sample_products.jsonl"

@app.route("/")
def index():
    return """
    <h1>MegaStore Search</h1>
    <form action="/search" method="get">
        <input type="text" name="q" placeholder="Digite sua pesquisa" />
        <input type="submit" value="Buscar" />
    </form>
    """

@app.route("/search")
def search():
    query = request.args.get("q", "")
    if not query:
        return "Informe uma query.", 400

    try:
        result = subprocess.run(
            ["/usr/local/bin/megastore_search", DATA_FILE, query],
            capture_output=True, text=True, check=True
        )
        return f"<pre>{result.stdout}</pre>"
    except subprocess.CalledProcessError as e:
        return f"Erro: {e}", 500

if __name__ == "__main__":
    app.run(host="0.0.0.0", port=5000)
