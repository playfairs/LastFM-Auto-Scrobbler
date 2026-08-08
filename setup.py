from setuptools import find_packages, setup

setup(
    name="lastfm-scrobbler",
    version="0.1.0",
    description="A CLI Last.fm scrobbler with reusable authentication, track discovery, multiple scrobbling modes, and timestamp strategies.",
    author="playfairs",
    license="GPL-3.0-only",
    python_requires=">=3.10",
    package_dir={"": "src"},
    packages=find_packages(where="src"),
    install_requires=["aiohttp>=3.8.0", "python-dotenv>=1.0.0", "typer>=0.9.0"],
    entry_points={
        "console_scripts": [
            "lastfm-scrobbler=main:app",
        ],
    },
)
